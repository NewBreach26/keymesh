//! Argon2id key derivation + AES-256-GCM authenticated encryption.

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use argon2::{Algorithm, Argon2, Params, Version};
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

pub const ENVELOPE_VERSION: u8 = 1;
pub const KDF_NAME: &str = "argon2id";
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 12;
const KEY_LEN: usize = 32;
/// Argon2id parameters (OWASP baseline): 19 MiB, 2 iterations, 1 lane.
const DEFAULT_M_COST: u32 = 19 * 1024;
const DEFAULT_T_COST: u32 = 2;
const DEFAULT_P_COST: u32 = 1;

#[derive(Debug, thiserror::Error)]
pub enum CryptoError {
    #[error("key derivation failed: {0}")]
    Kdf(String),
    #[error("encryption failed")]
    Encrypt,
    /// Wrong password or tampered data (GCM authentication failure).
    #[error("decryption failed: wrong password or corrupted data")]
    Auth,
    #[error("invalid envelope: {0}")]
    Format(String),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
}

/// Self-describing encrypted container; binary fields are base64 (standard).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncryptedEnvelope {
    pub version: u8,
    pub kdf: String,
    pub m_cost: u32,
    pub t_cost: u32,
    pub p_cost: u32,
    pub salt: String,
    pub nonce: String,
    pub ciphertext: String,
}

impl EncryptedEnvelope {
    pub fn to_json(&self) -> Result<String, CryptoError> {
        Ok(serde_json::to_string(self)?)
    }
    pub fn to_json_pretty(&self) -> Result<String, CryptoError> {
        Ok(serde_json::to_string_pretty(self)?)
    }
    pub fn from_json(s: &str) -> Result<Self, CryptoError> {
        Ok(serde_json::from_str(s)?)
    }
    pub fn from_json_bytes(b: &[u8]) -> Result<Self, CryptoError> {
        Ok(serde_json::from_slice(b)?)
    }
}

fn derive_key(
    password: &str,
    salt: &[u8],
    m: u32,
    t: u32,
    p: u32,
) -> Result<Zeroizing<[u8; KEY_LEN]>, CryptoError> {
    let params = Params::new(m, t, p, Some(KEY_LEN)).map_err(|e| CryptoError::Kdf(e.to_string()))?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = Zeroizing::new([0u8; KEY_LEN]);
    argon
        .hash_password_into(password.as_bytes(), salt, key.as_mut())
        .map_err(|e| CryptoError::Kdf(e.to_string()))?;
    Ok(key)
}

/// Encrypt `plaintext` under a key derived from `password` (fresh random salt + nonce).
pub fn encrypt_bytes(plaintext: &[u8], password: &str) -> Result<EncryptedEnvelope, CryptoError> {
    let mut salt = [0u8; SALT_LEN];
    let mut nonce = [0u8; NONCE_LEN];
    let mut rng = rand::rngs::OsRng;
    rng.fill_bytes(&mut salt);
    rng.fill_bytes(&mut nonce);
    let key = derive_key(password, &salt, DEFAULT_M_COST, DEFAULT_T_COST, DEFAULT_P_COST)?;
    let cipher = Aes256Gcm::new_from_slice(key.as_ref()).map_err(|_| CryptoError::Encrypt)?;
    let ct = cipher
        .encrypt(Nonce::from_slice(&nonce), plaintext)
        .map_err(|_| CryptoError::Encrypt)?;
    Ok(EncryptedEnvelope {
        version: ENVELOPE_VERSION,
        kdf: KDF_NAME.to_string(),
        m_cost: DEFAULT_M_COST,
        t_cost: DEFAULT_T_COST,
        p_cost: DEFAULT_P_COST,
        salt: B64.encode(salt),
        nonce: B64.encode(nonce),
        ciphertext: B64.encode(ct),
    })
}

/// Decrypt an envelope. Wrong password or tampering => `CryptoError::Auth`.
pub fn decrypt_bytes(env: &EncryptedEnvelope, password: &str) -> Result<Vec<u8>, CryptoError> {
    if env.version != ENVELOPE_VERSION {
        return Err(CryptoError::Format(format!("unsupported version {}", env.version)));
    }
    if env.kdf != KDF_NAME {
        return Err(CryptoError::Format(format!("unsupported kdf {}", env.kdf)));
    }
    let salt = B64.decode(&env.salt).map_err(|e| CryptoError::Format(e.to_string()))?;
    let nonce = B64.decode(&env.nonce).map_err(|e| CryptoError::Format(e.to_string()))?;
    let ct = B64.decode(&env.ciphertext).map_err(|e| CryptoError::Format(e.to_string()))?;
    if nonce.len() != NONCE_LEN {
        return Err(CryptoError::Format("bad nonce length".into()));
    }
    let key = derive_key(password, &salt, env.m_cost, env.t_cost, env.p_cost)?;
    let cipher = Aes256Gcm::new_from_slice(key.as_ref()).map_err(|_| CryptoError::Auth)?;
    cipher
        .decrypt(Nonce::from_slice(&nonce), ct.as_ref())
        .map_err(|_| CryptoError::Auth)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_wrong_password() {
        let env = encrypt_bytes("机密 secret 数据".as_bytes(), "correct horse").unwrap();
        let json = env.to_json().unwrap();
        let env2 = EncryptedEnvelope::from_json(&json).unwrap();
        assert_eq!(decrypt_bytes(&env2, "correct horse").unwrap(), "机密 secret 数据".as_bytes());
        assert!(matches!(decrypt_bytes(&env2, "wrong"), Err(CryptoError::Auth)));
    }

    #[test]
    fn tamper_detected_and_fresh_nonce() {
        let a = encrypt_bytes(b"x", "pw").unwrap();
        let b = encrypt_bytes(b"x", "pw").unwrap();
        assert_ne!(a.salt, b.salt);
        assert_ne!(a.nonce, b.nonce);
        let mut ct = B64.decode(&a.ciphertext).unwrap();
        ct[0] ^= 1;
        let mut t = a.clone();
        t.ciphertext = B64.encode(ct);
        assert!(matches!(decrypt_bytes(&t, "pw"), Err(CryptoError::Auth)));
    }
}
