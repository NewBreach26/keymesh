use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use x25519_dalek::{PublicKey, StaticSecret};

use crate::identity::{parse_tox_id, OnlineStatus};
use crate::{NetError, NetResult};

// ───────────────────────── E2E packet crypto ─────────────────────────

const PACKET_VERSION: u8 = 1;
const NONCE_LEN: usize = 12;

fn derive_key(my_secret: &[u8; 32], peer_public: &[u8; 32]) -> Key {
    let shared = StaticSecret::from(*my_secret).diffie_hellman(&PublicKey::from(*peer_public));
    let mut h = Sha256::new();
    h.update(b"keymesh-p2p-v1");
    h.update(shared.as_bytes());
    let digest = h.finalize();
    *Key::from_slice(&digest)
}

/// Seal a plaintext for a peer: X25519 shared secret -> SHA-256 -> ChaCha20-Poly1305.
/// Packet layout: `version(1) || nonce(12) || ciphertext+tag`.
pub fn seal_p2p_packet(
    my_secret: &[u8; 32],
    peer_public: &[u8; 32],
    plaintext: &[u8],
) -> NetResult<Vec<u8>> {
    let cipher = ChaCha20Poly1305::new(&derive_key(my_secret, peer_public));
    let mut nonce = [0u8; NONCE_LEN];
    rand::rngs::OsRng.fill_bytes(&mut nonce);
    let ct = cipher
        .encrypt(
            Nonce::from_slice(&nonce),
            Payload { msg: plaintext, aad: &[PACKET_VERSION] },
        )
        .map_err(|_| NetError::AuthenticationFailed)?;
    let mut out = Vec::with_capacity(1 + NONCE_LEN + ct.len());
    out.push(PACKET_VERSION);
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&ct);
    Ok(out)
}

/// Open a packet sealed by `seal_p2p_packet`. Tampering yields `AuthenticationFailed`.
pub fn open_p2p_packet(
    my_secret: &[u8; 32],
    peer_public: &[u8; 32],
    packet: &[u8],
) -> NetResult<Vec<u8>> {
    if packet.len() < 1 + NONCE_LEN + 16 || packet[0] != PACKET_VERSION {
        return Err(NetError::MalformedPacket);
    }
    let cipher = ChaCha20Poly1305::new(&derive_key(my_secret, peer_public));
    cipher
        .decrypt(
            Nonce::from_slice(&packet[1..1 + NONCE_LEN]),
            Payload { msg: &packet[1 + NONCE_LEN..], aad: &[PACKET_VERSION] },
        )
        .map_err(|_| NetError::AuthenticationFailed)
}

// ───────────────────────── Message model ─────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SharedCredentialPayload {
    pub title: String,
    pub url: String,
    pub username: String,
    pub password: String,
    pub tags: Vec<String>,
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TransferStatus {
    WaitingAccept,
    Transferring { progress: f32, speed_mbps: f32 },
    Paused { progress: f32 },
    Completed,
    Cancelled,
}

impl TransferStatus {
    /// Progress 0..=100.
    pub fn progress_percent(&self) -> f32 {
        match self {
            TransferStatus::WaitingAccept | TransferStatus::Cancelled => 0.0,
            TransferStatus::Transferring { progress, .. } | TransferStatus::Paused { progress } => *progress,
            TransferStatus::Completed => 100.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FileTransferPayload {
    pub transfer_id: String,
    pub file_name: String,
    pub size_bytes: u64,
    pub status: TransferStatus,
}

impl FileTransferPayload {
    pub fn size_mb(&self) -> f64 {
        self.size_bytes as f64 / 1_048_576.0
    }
    /// e.g. "14.8 MB"
    pub fn size_label(&self) -> String {
        let b = self.size_bytes as f64;
        if b >= 1_073_741_824.0 {
            format!("{:.1} GB", b / 1_073_741_824.0)
        } else if b >= 1_048_576.0 {
            format!("{:.1} MB", b / 1_048_576.0)
        } else {
            format!("{:.1} KB", b / 1024.0)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MessageKind {
    Text(String),
    FileTransfer(FileTransferPayload),
    SharedCredential(SharedCredentialPayload),
    CallLog { summary: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeliveryState {
    Sending,
    Delivered,
    QueuedOffline,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatMessage {
    pub id: String,
    pub outgoing: bool,
    /// Display time label, e.g. "14:20".
    pub time: String,
    pub kind: MessageKind,
    pub delivery: DeliveryState,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Friend {
    pub id: String,
    pub name: String,
    pub avatar_char: char,
    pub status: OnlineStatus,
    pub last_preview: String,
    pub last_time: String,
    pub unread: u32,
    pub is_own_device: bool,
    pub messages: Vec<ChatMessage>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FriendRequest {
    pub id: String,
    pub tox_id: String,
    pub name: String,
    pub avatar_char: char,
    pub message: String,
    pub time: String,
}

fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

fn now_label() -> String {
    chrono::Local::now().format("%H:%M").to_string()
}

const DEFAULT_SPEED_MBPS: f32 = 4.2;

fn preview_of(kind: &MessageKind) -> String {
    match kind {
        MessageKind::Text(t) => t.clone(),
        MessageKind::FileTransfer(f) => format!("[文件] {}", f.file_name),
        MessageKind::SharedCredential(c) => format!("[加密凭证] {}", c.title),
        MessageKind::CallLog { summary } => summary.clone(),
    }
}

// ───────────────────────── Engine ─────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessengerEngine {
    pub friends: Vec<Friend>,
    pub friend_requests: Vec<FriendRequest>,
    /// Tox IDs of requests we sent that await acceptance.
    pub sent_requests: Vec<String>,
    pub selected_friend_id: Option<String>,
}

impl Default for MessengerEngine {
    fn default() -> Self {
        Self { friends: vec![], friend_requests: vec![], sent_requests: vec![], selected_friend_id: None }
    }
}

fn msg(id: &str, outgoing: bool, time: &str, kind: MessageKind, delivery: DeliveryState) -> ChatMessage {
    ChatMessage { id: id.to_string(), outgoing, time: time.to_string(), kind, delivery }
}

#[allow(clippy::too_many_arguments)]
fn friend(
    id: &str,
    name: &str,
    avatar: char,
    status: OnlineStatus,
    preview: &str,
    time: &str,
    unread: u32,
    own: bool,
    messages: Vec<ChatMessage>,
) -> Friend {
    Friend {
        id: id.to_string(),
        name: name.to_string(),
        avatar_char: avatar,
        status,
        last_preview: preview.to_string(),
        last_time: time.to_string(),
        unread,
        is_own_device: own,
        messages,
    }
}

impl MessengerEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn seeded_demo() -> Self {
        use DeliveryState::Delivered;
        let deploy = FileTransferPayload {
            transfer_id: "xfer-deploy-guide".into(),
            file_name: "deploy_guide_v2.4.pdf".into(),
            size_bytes: (14.8_f64 * 1_048_576.0).round() as u64,
            status: TransferStatus::Transferring { progress: 68.0, speed_mbps: 4.2 },
        };
        let cred = SharedCredentialPayload {
            title: "测试环境数据库面板".into(),
            url: "https://db-staging.internal:8080".into(),
            username: "readonly_qa".into(),
            password: "Km!demo-Passw0rd#2025".into(),
            tags: vec!["测试环境".into(), "数据库".into()],
            notes: "只读账号，仅限 QA 联调使用。".into(),
        };
        let chen_msgs = vec![
            msg("m-chen-1", false, "14:20", MessageKind::Text("刚把测试库权限开好了，连不通随时语音叫我。".into()), Delivered),
            msg("m-chen-2", true, "14:21", MessageKind::Text("收到，我把最新的部署文档和内网入口发你。".into()), Delivered),
            msg("m-chen-3", true, "14:21", MessageKind::FileTransfer(deploy), Delivered),
            msg("m-chen-4", false, "14:22", MessageKind::SharedCredential(cred), Delivered),
            msg("m-chen-5", false, "14:22", MessageKind::CallLog { summary: "语音通话 · 时长 05:12".into() }, Delivered),
        ];
        let friends = vec![
            friend("friend-chen", "陈明 (运维)", '陈', OnlineStatus::Online, "[加密凭证] 测试环境数据库", "14:22", 0, false, chen_msgs),
            friend("friend-wang", "王芳", '王', OnlineStatus::Online, "备份包发你了，收一下", "11:05", 2, false, vec![
                msg("m-wang-1", false, "11:04", MessageKind::Text("今天的加密备份我整理好了。".into()), Delivered),
                msg("m-wang-2", false, "11:05", MessageKind::Text("备份包发你了，收一下".into()), Delivered),
            ]),
            friend("friend-alex", "Alex (前端)", 'A', OnlineStatus::Away, "语音通话 08:24", "昨天", 0, false, vec![
                msg("m-alex-1", false, "昨天", MessageKind::CallLog { summary: "语音通话 08:24".into() }, Delivered),
            ]),
            friend("friend-macbook", "家里 MacBook", '家', OnlineStatus::Online, "保险库已同步", "09:30", 0, true, vec![
                msg("m-mac-1", false, "09:30", MessageKind::Text("保险库已同步".into()), Delivered),
            ]),
            friend("friend-zhao", "赵雷", '赵', OnlineStatus::Offline, "好的收到", "周一", 0, false, vec![
                msg("m-zhao-1", true, "周一", MessageKind::Text("资料明天发你。".into()), Delivered),
                msg("m-zhao-2", false, "周一", MessageKind::Text("好的收到".into()), Delivered),
            ]),
        ];
        Self {
            friends,
            friend_requests: vec![FriendRequest {
                id: "req-zhou".into(),
                tox_id: crate::identity::ToxIdentity::from_secret_bytes([0x5Au8; 32]).tox_id(),
                name: "周婷 (产品)".into(),
                avatar_char: '周',
                message: "你好，我是产品组的周婷，请求添加你为好友。".into(),
                time: "10:12".into(),
            }],
            sent_requests: vec![],
            selected_friend_id: Some("friend-chen".into()),
        }
    }

    // ── lookup ──
    pub fn friend(&self, id: &str) -> Option<&Friend> {
        self.friends.iter().find(|f| f.id == id)
    }

    pub fn friend_mut(&mut self, id: &str) -> NetResult<&mut Friend> {
        self.friends.iter_mut().find(|f| f.id == id).ok_or_else(|| NetError::FriendNotFound(id.to_string()))
    }

    pub fn selected_friend(&self) -> Option<&Friend> {
        self.selected_friend_id.as_deref().and_then(|id| self.friend(id))
    }

    pub fn select_friend(&mut self, id: &str) -> NetResult<()> {
        let f = self.friend_mut(id)?;
        f.unread = 0;
        self.selected_friend_id = Some(id.to_string());
        Ok(())
    }

    pub fn total_unread(&self) -> u32 {
        self.friends.iter().map(|f| f.unread).sum()
    }

    fn push(&mut self, friend_id: &str, outgoing: bool, kind: MessageKind, delivery: Option<DeliveryState>) -> NetResult<String> {
        let f = self.friend_mut(friend_id)?;
        let delivery = delivery.unwrap_or(if f.status == OnlineStatus::Offline {
            DeliveryState::QueuedOffline
        } else {
            DeliveryState::Delivered
        });
        let id = new_id();
        let time = now_label();
        f.last_preview = preview_of(&kind);
        f.last_time = time.clone();
        f.messages.push(ChatMessage { id: id.clone(), outgoing, time, kind, delivery });
        Ok(id)
    }

    // ── sending ──
    /// Returns the new message id. Offline friends get `QueuedOffline`, others `Delivered`.
    pub fn send_text(&mut self, friend_id: &str, text: &str) -> NetResult<String> {
        self.push(friend_id, true, MessageKind::Text(text.to_string()), None)
    }

    /// Starts an outgoing transfer in `WaitingAccept`; returns the message id.
    pub fn send_file(&mut self, friend_id: &str, file_name: &str, size_bytes: u64) -> NetResult<String> {
        let payload = FileTransferPayload {
            transfer_id: new_id(),
            file_name: file_name.to_string(),
            size_bytes,
            status: TransferStatus::WaitingAccept,
        };
        self.push(friend_id, true, MessageKind::FileTransfer(payload), None)
    }

    pub fn share_credential(&mut self, friend_id: &str, payload: SharedCredentialPayload) -> NetResult<String> {
        self.push(friend_id, true, MessageKind::SharedCredential(payload), None)
    }

    pub fn append_call_log(&mut self, friend_id: &str, summary: &str) -> NetResult<String> {
        self.push(friend_id, false, MessageKind::CallLog { summary: summary.to_string() }, Some(DeliveryState::Delivered))
    }

    /// Simulate an incoming text (also bumps unread unless the friend is selected).
    pub fn receive_text(&mut self, friend_id: &str, text: &str) -> NetResult<String> {
        let selected = self.selected_friend_id.as_deref() == Some(friend_id);
        let id = self.push(friend_id, false, MessageKind::Text(text.to_string()), Some(DeliveryState::Delivered))?;
        if !selected {
            self.friend_mut(friend_id)?.unread += 1;
        }
        Ok(id)
    }

    // ── transfers (addressed by message id or transfer_id) ──
    fn transfer_mut(&mut self, friend_id: &str, id: &str) -> NetResult<&mut FileTransferPayload> {
        let f = self.friend_mut(friend_id)?;
        f.messages
            .iter_mut()
            .find_map(|m| match &mut m.kind {
                MessageKind::FileTransfer(p) if m.id == id || p.transfer_id == id => Some(p),
                _ => None,
            })
            .ok_or_else(|| NetError::TransferNotFound(id.to_string()))
    }

    /// WaitingAccept -> Transferring { 0, 4.2 MB/s }.
    pub fn accept_transfer(&mut self, friend_id: &str, message_id: &str) -> NetResult<()> {
        let t = self.transfer_mut(friend_id, message_id)?;
        match t.status {
            TransferStatus::WaitingAccept => {
                t.status = TransferStatus::Transferring { progress: 0.0, speed_mbps: DEFAULT_SPEED_MBPS };
                Ok(())
            }
            _ => Err(NetError::InvalidState),
        }
    }

    /// Transferring <-> Paused.
    pub fn toggle_transfer_pause(&mut self, friend_id: &str, message_id: &str) -> NetResult<()> {
        let t = self.transfer_mut(friend_id, message_id)?;
        t.status = match t.status {
            TransferStatus::Transferring { progress, .. } => TransferStatus::Paused { progress },
            TransferStatus::Paused { progress } => {
                TransferStatus::Transferring { progress, speed_mbps: DEFAULT_SPEED_MBPS }
            }
            _ => return Err(NetError::InvalidState),
        };
        Ok(())
    }

    /// Any non-completed transfer -> Cancelled.
    pub fn cancel_transfer(&mut self, friend_id: &str, message_id: &str) -> NetResult<()> {
        let t = self.transfer_mut(friend_id, message_id)?;
        match t.status {
            TransferStatus::Completed | TransferStatus::Cancelled => Err(NetError::InvalidState),
            _ => {
                t.status = TransferStatus::Cancelled;
                Ok(())
            }
        }
    }

    /// Advance all active transfers by `dt_secs` seconds.
    pub fn tick_transfers(&mut self, dt_secs: f64) {
        for f in &mut self.friends {
            for m in &mut f.messages {
                if let MessageKind::FileTransfer(p) = &mut m.kind {
                    if let TransferStatus::Transferring { progress, speed_mbps } = p.status {
                        let total_mb = p.size_mb().max(0.001);
                        let new = progress as f64 + (speed_mbps as f64 * dt_secs / total_mb) * 100.0;
                        p.status = if new >= 100.0 {
                            TransferStatus::Completed
                        } else {
                            TransferStatus::Transferring { progress: new as f32, speed_mbps }
                        };
                    }
                }
            }
        }
    }

    // ── friend requests ──
    /// Validates the 76-hex Tox ID (incl. checksum) and records an outgoing request.
    pub fn send_friend_request(&mut self, tox_id: &str, _message: &str) -> NetResult<()> {
        let tox_id = tox_id.trim().to_uppercase();
        parse_tox_id(&tox_id)?;
        if !self.sent_requests.contains(&tox_id) {
            self.sent_requests.push(tox_id);
        }
        Ok(())
    }

    /// Accepts a pending request; returns the new friend's id.
    pub fn accept_friend_request(&mut self, request_id: &str) -> NetResult<String> {
        let pos = self
            .friend_requests
            .iter()
            .position(|r| r.id == request_id)
            .ok_or_else(|| NetError::FriendNotFound(request_id.to_string()))?;
        let r = self.friend_requests.remove(pos);
        let id = format!("friend-{}", new_id());
        self.friends.push(Friend {
            id: id.clone(),
            name: r.name,
            avatar_char: r.avatar_char,
            status: OnlineStatus::Online,
            last_preview: "你们已成为好友".into(),
            last_time: now_label(),
            unread: 0,
            is_own_device: false,
            messages: vec![],
        });
        Ok(id)
    }

    pub fn reject_friend_request(&mut self, request_id: &str) -> NetResult<()> {
        let pos = self
            .friend_requests
            .iter()
            .position(|r| r.id == request_id)
            .ok_or_else(|| NetError::FriendNotFound(request_id.to_string()))?;
        self.friend_requests.remove(pos);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::ToxIdentity;
    use std::net::UdpSocket;

    #[test]
    fn e2e_roundtrip_and_tamper() {
        let a = ToxIdentity::generate();
        let b = ToxIdentity::generate();
        let pkt = seal_p2p_packet(&a.secret_key_bytes(), &b.public_key_bytes(), "你好，加密世界".as_bytes()).unwrap();
        let pt = open_p2p_packet(&b.secret_key_bytes(), &a.public_key_bytes(), &pkt).unwrap();
        assert_eq!(pt, "你好，加密世界".as_bytes());
        let mut bad = pkt.clone();
        let last = bad.len() - 1;
        bad[last] ^= 0x01;
        assert_eq!(open_p2p_packet(&b.secret_key_bytes(), &a.public_key_bytes(), &bad), Err(NetError::AuthenticationFailed));
        // wrong key
        let c = ToxIdentity::generate();
        assert!(open_p2p_packet(&c.secret_key_bytes(), &a.public_key_bytes(), &pkt).is_err());
        assert_eq!(open_p2p_packet(&b.secret_key_bytes(), &a.public_key_bytes(), &[1, 2, 3]), Err(NetError::MalformedPacket));
    }

    #[test]
    fn udp_loopback_e2e() {
        let a = ToxIdentity::generate();
        let b = ToxIdentity::generate();
        let sa = UdpSocket::bind("127.0.0.1:0").unwrap();
        let sb = UdpSocket::bind("127.0.0.1:0").unwrap();
        sb.set_read_timeout(Some(std::time::Duration::from_secs(3))).unwrap();
        let pkt = seal_p2p_packet(&a.secret_key_bytes(), &b.public_key_bytes(), b"hello over udp").unwrap();
        sa.send_to(&pkt, sb.local_addr().unwrap()).unwrap();
        let mut buf = [0u8; 2048];
        let (n, _) = sb.recv_from(&mut buf).unwrap();
        let pt = open_p2p_packet(&b.secret_key_bytes(), &a.public_key_bytes(), &buf[..n]).unwrap();
        assert_eq!(pt, b"hello over udp");
    }

    #[test]
    fn seeded_demo_shape() {
        let e = MessengerEngine::seeded_demo();
        assert_eq!(e.friends.len(), 5);
        assert_eq!(e.friend_requests.len(), 1);
        assert_eq!(e.total_unread(), 2);
        assert_eq!(e.selected_friend().unwrap().messages.len(), 5);
        assert_eq!(e.friend("friend-chen").unwrap().last_preview, "[加密凭证] 测试环境数据库");
    }

    #[test]
    fn file_transfer_transitions() {
        let mut e = MessengerEngine::seeded_demo();
        let mid = "m-chen-3";
        e.toggle_transfer_pause("friend-chen", mid).unwrap();
        let st = |e: &MessengerEngine| match &e.friend("friend-chen").unwrap().messages[2].kind {
            MessageKind::FileTransfer(p) => p.status.clone(),
            _ => panic!(),
        };
        assert_eq!(st(&e), TransferStatus::Paused { progress: 68.0 });
        e.tick_transfers(100.0);
        assert_eq!(st(&e), TransferStatus::Paused { progress: 68.0 });
        e.toggle_transfer_pause("friend-chen", mid).unwrap();
        e.tick_transfers(1.0);
        assert!(st(&e).progress_percent() > 68.0);
        e.tick_transfers(100.0);
        assert_eq!(st(&e), TransferStatus::Completed);
        assert!(e.cancel_transfer("friend-chen", mid).is_err());

        let id = e.send_file("friend-wang", "a.zip", 10 * 1_048_576).unwrap();
        e.accept_transfer("friend-wang", &id).unwrap();
        e.cancel_transfer("friend-wang", &id).unwrap();
        assert!(e.accept_transfer("friend-wang", &id).is_err());
    }

    #[test]
    fn messaging_and_requests() {
        let mut e = MessengerEngine::seeded_demo();
        e.send_text("friend-zhao", "在吗").unwrap();
        let z = e.friend("friend-zhao").unwrap();
        assert_eq!(z.messages.last().unwrap().delivery, DeliveryState::QueuedOffline);
        e.select_friend("friend-wang").unwrap();
        assert_eq!(e.total_unread(), 0);
        e.append_call_log("friend-wang", "语音通话 · 时长 00:10").unwrap();
        let fid = e.accept_friend_request("req-zhou").unwrap();
        assert!(e.friend(&fid).is_some());
        assert!(e.reject_friend_request("req-zhou").is_err());
        let id = ToxIdentity::generate().tox_id();
        e.send_friend_request(&id, "hi").unwrap();
        assert!(e.send_friend_request("ABC", "hi").is_err());
    }
}
