use rand::RngCore;
use serde::{Deserialize, Serialize};
use x25519_dalek::{PublicKey, StaticSecret};

use crate::{NetError, NetResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OnlineStatus {
    Online,
    Away,
    Busy,
    Offline,
}

impl OnlineStatus {
    pub fn label_zh(&self) -> &'static str {
        match self {
            OnlineStatus::Online => "在线",
            OnlineStatus::Away => "离开",
            OnlineStatus::Busy => "忙碌",
            OnlineStatus::Offline => "离线",
        }
    }
}

/// Default public STUN servers prioritizing low-latency mainland China nodes plus global fallbacks.
/// Users can append custom `turn:` relays (e.g. `turn:user:pass@host:3478`) one per line.
pub const DEFAULT_STUN_TURN_SERVERS: &[&str] = &[
    "stun:stun.qq.com:3478",
    "stun:stun.miwifi.com:3478",
    "stun:stun.chat.bilibili.com:3478",
    "stun:stun.hitv.com:3478",
    "stun:stun.cloudflare.com:3478",
    "stun:stun.l.google.com:19302",
];

/// Tox-style identity: X25519 keypair + nospam + checksum.
/// Tox ID = PUBLIC_KEY(32B) || NOSPAM(4B) || CHECKSUM(2B) => 76 uppercase hex chars.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToxIdentity {
    secret_key: [u8; 32],
    public_key: [u8; 32],
    nospam: [u8; 4],
    pub nickname: String,
    pub status_message: String,
    pub online_status: OnlineStatus,
    pub p2p_enabled: bool,
    pub stun_turn_server: String,
}

/// Tox checksum: XOR of all 2-byte chunks of (public key || nospam).
pub fn tox_checksum(data: &[u8]) -> [u8; 2] {
    let mut c = [0u8; 2];
    for (i, b) in data.iter().enumerate() {
        c[i % 2] ^= b;
    }
    c
}

/// Validate a 76-hex-char Tox ID (checksum included). Returns the 32-byte public key.
pub fn parse_tox_id(id: &str) -> NetResult<[u8; 32]> {
    if id.len() != 76 {
        return Err(NetError::InvalidToxId);
    }
    let bytes = hex::decode(id).map_err(|_| NetError::InvalidToxId)?;
    if tox_checksum(&bytes[..36]) != [bytes[36], bytes[37]] {
        return Err(NetError::InvalidToxId);
    }
    let mut pk = [0u8; 32];
    pk.copy_from_slice(&bytes[..32]);
    Ok(pk)
}

impl ToxIdentity {
    /// Generate a fresh random identity with default profile.
    pub fn generate() -> Self {
        let secret = StaticSecret::random_from_rng(rand::rngs::OsRng);
        let mut nospam = [0u8; 4];
        rand::rngs::OsRng.fill_bytes(&mut nospam);
        Self::from_parts(secret.to_bytes(), nospam)
    }

    pub fn from_secret_bytes(secret: [u8; 32]) -> Self {
        let mut nospam = [0u8; 4];
        rand::rngs::OsRng.fill_bytes(&mut nospam);
        Self::from_parts(secret, nospam)
    }

    fn from_parts(secret_key: [u8; 32], nospam: [u8; 4]) -> Self {
        let public_key = PublicKey::from(&StaticSecret::from(secret_key)).to_bytes();
        let nickname = std::env::var("USERNAME")
            .or_else(|_| std::env::var("USER"))
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "KeyMesh 用户".to_string());
        Self {
            secret_key,
            public_key,
            nospam,
            nickname,
            status_message: String::new(),
            online_status: OnlineStatus::Online,
            p2p_enabled: true,
            stun_turn_server: Self::default_stun_turn_text(),
        }
    }

    /// Default newline-separated STUN/TURN server list (mainland China + global fallbacks).
    pub fn default_stun_turn_text() -> String {
        DEFAULT_STUN_TURN_SERVERS.join("\n")
    }

    /// Parse configured STUN/TURN servers (one per line or comma-separated, ignoring empty lines).
    pub fn stun_turn_list(&self) -> Vec<String> {
        self.stun_turn_server
            .split(|c| c == '\n' || c == '\r' || c == ',')
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.starts_with('#'))
            .map(ToOwned::to_owned)
            .collect()
    }

    /// Restore the built-in default STUN/TURN server list.
    pub fn reset_default_stun_turn(&mut self) {
        self.stun_turn_server = Self::default_stun_turn_text();
    }

    pub fn public_key_bytes(&self) -> [u8; 32] {
        self.public_key
    }

    pub fn secret_key_bytes(&self) -> [u8; 32] {
        self.secret_key
    }

    pub fn public_key_hex(&self) -> String {
        hex::encode_upper(self.public_key)
    }

    pub fn nospam_hex(&self) -> String {
        hex::encode_upper(self.nospam)
    }

    /// Re-roll the nospam value (changes the Tox ID, keeps the keypair).
    pub fn regenerate_nospam(&mut self) {
        rand::rngs::OsRng.fill_bytes(&mut self.nospam);
    }

    /// Full 76 uppercase hex char Tox ID.
    pub fn tox_id(&self) -> String {
        let mut buf = Vec::with_capacity(38);
        buf.extend_from_slice(&self.public_key);
        buf.extend_from_slice(&self.nospam);
        let cs = tox_checksum(&buf);
        buf.extend_from_slice(&cs);
        hex::encode_upper(buf)
    }

    /// e.g. `76518406F6A9...9A4C` (first 12 + last 4 chars).
    pub fn short_display(&self) -> String {
        let id = self.tox_id();
        format!("{}...{}", &id[..12], &id[id.len() - 4..])
    }

    /// QR payload for add-friend scanning.
    pub fn qr_uri(&self) -> String {
        format!("tox:{}", self.tox_id())
    }

    pub fn set_status(&mut self, status: OnlineStatus) {
        self.online_status = status;
    }
}

impl Default for ToxIdentity {
    fn default() -> Self {
        Self::generate()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tox_id_is_76_uppercase_hex_with_valid_checksum() {
        let mut id = ToxIdentity::generate();
        assert!(!id.nickname.is_empty());
        assert_eq!(id.online_status, OnlineStatus::Online);
        assert!(id.p2p_enabled);
        assert!(!id.stun_turn_server.is_empty());
        let servers = id.stun_turn_list();
        assert_eq!(servers.len(), DEFAULT_STUN_TURN_SERVERS.len());
        assert!(servers.iter().any(|s| s.contains("stun.qq.com")));
        assert!(servers.iter().any(|s| s.contains("stun.miwifi.com")));

        let tid = id.tox_id();
        assert_eq!(tid.len(), 76);
        assert!(tid.chars().all(|c| matches!(c, '0'..='9' | 'A'..='F')));

        let pk = parse_tox_id(&tid).expect("valid tox id");
        assert_eq!(pk, id.public_key_bytes());

        // Short display: 12 + "..." + 4
        let short = id.short_display();
        assert_eq!(short.len(), 19);
        assert_eq!(&short[..12], &tid[..12]);
        assert_eq!(&short[12..15], "...");
        assert_eq!(&short[15..], &tid[72..]);

        assert_eq!(id.qr_uri(), format!("tox:{tid}"));

        // Tampered checksum fails
        let mut bad = tid.clone().into_bytes();
        bad[75] = if bad[75] == b'0' { b'1' } else { b'0' };
        assert_eq!(parse_tox_id(&String::from_utf8(bad).unwrap()), Err(NetError::InvalidToxId));
        assert_eq!(parse_tox_id("SHORT"), Err(NetError::InvalidToxId));

        // Regenerate nospam keeps public key and produces valid 76-hex ID
        let orig_pk = id.public_key_bytes();
        id.regenerate_nospam();
        assert_eq!(id.public_key_bytes(), orig_pk);
        assert_eq!(parse_tox_id(&id.tox_id()).unwrap(), orig_pk);
    }

    #[test]
    fn online_status_labels_zh() {
        assert_eq!(OnlineStatus::Online.label_zh(), "在线");
        assert_eq!(OnlineStatus::Away.label_zh(), "离开");
        assert_eq!(OnlineStatus::Busy.label_zh(), "忙碌");
        assert_eq!(OnlineStatus::Offline.label_zh(), "离线");
    }
}
