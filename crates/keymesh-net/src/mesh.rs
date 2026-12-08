use serde::{Deserialize, Serialize};

use crate::{NetError, NetResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeviceOs {
    Windows,
    MacOs,
    Linux,
    Android,
    Ios,
}

impl DeviceOs {
    pub fn label(&self) -> &'static str {
        match self {
            DeviceOs::Windows => "Windows",
            DeviceOs::MacOs => "macOS",
            DeviceOs::Linux => "Linux",
            DeviceOs::Android => "Android",
            DeviceOs::Ios => "iOS",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SyncState {
    Synced,
    Syncing { done: u32, total: u32 },
    Offline,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairedDevice {
    pub id: String,
    pub name: String,
    pub os: DeviceOs,
    pub sync_state: SyncState,
    /// e.g. "刚刚", "昨天 22:15"
    pub last_seen: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingSession {
    /// e.g. "KM-4F7A-92C1"
    pub pairing_code: String,
    pub qr_payload: String,
    pub remaining_secs: u32,
}

pub const PAIRING_TTL_SECS: u32 = 300;

/// "02:45"
pub fn format_countdown(secs: u32) -> String {
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

impl PairingSession {
    pub fn countdown_label(&self) -> String {
        format_countdown(self.remaining_secs)
    }
    pub fn is_expired(&self) -> bool {
        self.remaining_secs == 0
    }
}

fn make_session(remaining_secs: u32) -> PairingSession {
    let raw = uuid::Uuid::new_v4().simple().to_string().to_uppercase();
    let code = format!("KM-{}-{}-{}", &raw[..4], &raw[4..8], &raw[8..12]);
    let secret = &raw[12..28];
    PairingSession { qr_payload: format!("keymesh://pair?code={code}&k={secret}"), pairing_code: code, remaining_secs }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceMeshEngine {
    pub current_device_name: String,
    pub current_device_os: DeviceOs,
    pub current_connected: bool,
    pub auto_sync: bool,
    pub devices: Vec<PairedDevice>,
    pub pairing: PairingSession,
    #[serde(skip)]
    sync_acc: f64,
}

fn dev(id: &str, name: &str, os: DeviceOs, sync_state: SyncState, last_seen: &str) -> PairedDevice {
    PairedDevice { id: id.into(), name: name.into(), os, sync_state, last_seen: last_seen.into() }
}

impl Default for DeviceMeshEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl DeviceMeshEngine {
    /// Production initial state: real local hostname/OS, zero pre-paired devices, fresh QR pairing session.
    pub fn new() -> Self {
        let current_device_name = std::env::var("COMPUTERNAME")
            .or_else(|_| std::env::var("HOSTNAME"))
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "本机设备".into());
        let current_device_os = if cfg!(target_os = "macos") {
            DeviceOs::MacOs
        } else if cfg!(target_os = "linux") {
            DeviceOs::Linux
        } else {
            DeviceOs::Windows
        };
        Self {
            current_device_name,
            current_device_os,
            current_connected: true,
            auto_sync: true,
            devices: Vec::new(),
            pairing: make_session(PAIRING_TTL_SECS),
            sync_acc: 0.0,
        }
    }

    pub fn seeded_demo() -> Self {
        let pairing = PairingSession {
            pairing_code: "KM-7F9A-3C2E-8B10".into(),
            qr_payload: "keymesh://pair?code=KM-7F9A-3C2E-8B10&k=76518406F6A9F221".into(),
            remaining_secs: 165, // 02:45
        };
        Self {
            current_device_name: "公司 Windows 工作站".into(),
            current_device_os: DeviceOs::Windows,
            current_connected: true,
            auto_sync: true,
            devices: vec![
                dev("dev-macbook", "个人 MacBook Pro", DeviceOs::MacOs, SyncState::Synced, "刚刚"),
                dev("dev-ubuntu", "家里 Ubuntu 主机", DeviceOs::Linux, SyncState::Offline, "昨天 22:15"),
                dev("dev-pixel", "Pixel 9 (Android)", DeviceOs::Android, SyncState::Syncing { done: 18, total: 48 }, "刚刚"),
            ],
            pairing,
            sync_acc: 0.0,
        }
    }

    pub fn device(&self, id: &str) -> Option<&PairedDevice> {
        self.devices.iter().find(|d| d.id == id)
    }

    pub fn rename_current_device(&mut self, name: &str) -> NetResult<()> {
        let n = name.trim();
        if n.is_empty() {
            return Err(NetError::InvalidState);
        }
        self.current_device_name = n.to_string();
        Ok(())
    }

    pub fn set_auto_sync(&mut self, on: bool) {
        self.auto_sync = on;
    }

    /// Start a full sync (48 records) on every device that is not offline.
    pub fn trigger_full_sync(&mut self) {
        for d in &mut self.devices {
            if d.sync_state != SyncState::Offline {
                d.sync_state = SyncState::Syncing { done: 0, total: 48 };
            }
        }
    }

    pub fn unbind_device(&mut self, device_id: &str) -> NetResult<()> {
        let pos = self
            .devices
            .iter()
            .position(|d| d.id == device_id)
            .ok_or_else(|| NetError::DeviceNotFound(device_id.to_string()))?;
        self.devices.remove(pos);
        Ok(())
    }

    /// New pairing code + QR with a fresh 5:00 window.
    pub fn refresh_pairing_qr(&mut self) {
        self.pairing = make_session(PAIRING_TTL_SECS);
    }

    /// Simulated new device scanning the QR: pairs a new Android phone. Fails if expired.
    pub fn complete_qr_pairing(&mut self) -> NetResult<String> {
        if self.pairing.is_expired() {
            return Err(NetError::InvalidState);
        }
        let id = format!("dev-{}", uuid::Uuid::new_v4().simple());
        self.devices.push(dev(&id, "新设备 (Android)", DeviceOs::Android, SyncState::Syncing { done: 0, total: 48 }, "刚刚"));
        self.refresh_pairing_qr();
        Ok(id)
    }

    /// Advance pairing countdown and sync progress.
    pub fn tick(&mut self, dt_secs: f64) {
        let dt = dt_secs.max(0.0);
        self.sync_acc += dt;
        let whole = self.sync_acc as u32;
        self.sync_acc -= whole as f64;
        self.pairing.remaining_secs = self.pairing.remaining_secs.saturating_sub(whole);
        // sync advances 8 records per second
        let step = (dt * 8.0).ceil() as u32;
        for d in &mut self.devices {
            if let SyncState::Syncing { done, total } = d.sync_state {
                let nd = done + step;
                d.sync_state = if nd >= total { SyncState::Synced } else { SyncState::Syncing { done: nd, total } };
            }
        }
    }

    pub fn pairing_countdown_label(&self) -> String {
        self.pairing.countdown_label()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mesh_pairing_countdown() {
        let mut m = DeviceMeshEngine::seeded_demo();
        assert_eq!(m.pairing_countdown_label(), "02:45");
        m.tick(5.0);
        assert_eq!(m.pairing_countdown_label(), "02:40");
        m.tick(1000.0);
        assert!(m.pairing.is_expired());
        assert!(m.complete_qr_pairing().is_err());
        m.refresh_pairing_qr();
        assert_eq!(m.pairing_countdown_label(), "05:00");
        let id = m.complete_qr_pairing().unwrap();
        assert!(m.device(&id).is_some());
        assert_eq!(m.devices.len(), 4);
    }

    #[test]
    fn mesh_sync_and_unbind() {
        let mut m = DeviceMeshEngine::seeded_demo();
        assert_eq!(m.devices.len(), 3);
        assert_eq!(m.device("dev-pixel").unwrap().sync_state, SyncState::Syncing { done: 18, total: 48 });
        m.tick(10.0);
        assert_eq!(m.device("dev-pixel").unwrap().sync_state, SyncState::Synced);
        assert_eq!(m.device("dev-ubuntu").unwrap().sync_state, SyncState::Offline);
        m.trigger_full_sync();
        assert!(matches!(m.device("dev-macbook").unwrap().sync_state, SyncState::Syncing { .. }));
        assert_eq!(m.device("dev-ubuntu").unwrap().sync_state, SyncState::Offline);
        m.rename_current_device("办公电脑").unwrap();
        assert!(m.rename_current_device("  ").is_err());
        m.unbind_device("dev-ubuntu").unwrap();
        assert!(m.unbind_device("dev-ubuntu").is_err());
    }
}
