//! KeyMesh networking layer: Tox-style identity, E2E messenger, voice call state machine,
//! and multi-device mesh. Pure state engines with real crypto; no UI dependencies.

pub mod identity;
pub mod mesh;
pub mod messenger;
pub mod voice;

pub use identity::*;
pub use mesh::*;
pub use messenger::*;
pub use voice::*;

/// Errors produced by the networking layer.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum NetError {
    #[error("数据包过短或格式错误")]
    MalformedPacket,
    #[error("数据包认证失败（可能被篡改）")]
    AuthenticationFailed,
    #[error("无效的 Tox ID")]
    InvalidToxId,
    #[error("好友不存在: {0}")]
    FriendNotFound(String),
    #[error("传输不存在: {0}")]
    TransferNotFound(String),
    #[error("设备不存在: {0}")]
    DeviceNotFound(String),
    #[error("当前状态不允许该操作")]
    InvalidState,
}

pub type NetResult<T> = Result<T, NetError>;
