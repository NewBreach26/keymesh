//! KeyMesh core library: encrypted vault, password generator, QR encoder.

pub mod crypto;
pub mod generator;
pub mod qr;
pub mod vault;

pub use crypto::{decrypt_bytes, encrypt_bytes, CryptoError, EncryptedEnvelope};
pub use generator::{evaluate_entropy_bits, evaluate_strength, generate_password, PasswordGenConfig, StrengthLevel};
pub use qr::QrMatrix;
pub use vault::{
    BadgeTone, CustomField, TagGroup, VaultError, VaultFilter, VaultRecord, VaultStore,
};
