//! Unified application state for KeyMesh (Vault, Messenger, Voice, Device Mesh, Settings).
//!
//! Shared across all desktop, mobile, tray-preview, and overlay screens in `screens/`.

use std::path::PathBuf;

use keymesh_core::{
    BadgeTone, PasswordGenConfig, VaultError, VaultFilter, VaultRecord, VaultStore,
    generate_password,
};
use keymesh_net::{
    CallPhase, DeviceMeshEngine, MessageKind, MessengerEngine, SharedCredentialPayload, SyncState,
    ToxIdentity, TransferStatus, VoiceEngine,
};

use crate::theme::{AvatarTone, ThemeMode};

/// Primary top-level navigation tabs (Desktop left rail & Mobile bottom bar).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum NavTab {
    #[default]
    Vault,
    Messenger,
    Devices,
    Settings,
}

impl NavTab {
    pub const ALL: [Self; 4] = [Self::Vault, Self::Messenger, Self::Devices, Self::Settings];

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Vault => "保险库",
            Self::Messenger => "通讯",
            Self::Devices => "设备",
            Self::Settings => "设置",
        }
    }
}

/// Active viewport / preview mode (`F3` cycles between these).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LayoutViewportMode {
    #[default]
    Desktop,
    MobilePreview,
    TrayStandbyPreview,
}

impl LayoutViewportMode {
    pub const fn cycle(self) -> Self {
        match self {
            Self::Desktop => Self::MobilePreview,
            Self::MobilePreview => Self::TrayStandbyPreview,
            Self::TrayStandbyPreview => Self::Desktop,
        }
    }

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Desktop => "桌面视图",
            Self::MobilePreview => "移动端预览 (390×844)",
            Self::TrayStandbyPreview => "托盘待机预览",
        }
    }
}

/// Sub-variant for `LayoutViewportMode::TrayStandbyPreview` (`tray-1` vs `tray-2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TrayPreviewVariant {
    #[default]
    IncomingCallBar,
    ContextMenuAndMiniCall,
}

/// Left sidebar sections inside the Settings screen (`D6b`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SettingsSection {
    #[default]
    Security,
    Appearance,
    NetworkVoice,
    Backup,
    AboutDesignSystem,
}

impl SettingsSection {
    pub const ALL: [Self; 5] = [
        Self::Security,
        Self::Appearance,
        Self::NetworkVoice,
        Self::Backup,
        Self::AboutDesignSystem,
    ];

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Security => "安全与锁定",
            Self::Appearance => "外观与语言",
            Self::NetworkVoice => "网络与语音",
            Self::Backup => "备份与数据",
            Self::AboutDesignSystem => "关于与设计规范",
        }
    }
}

/// Manages OS clipboard access with an automatic countdown clear for copied secrets.
#[derive(Debug, Clone)]
pub struct ClipboardGuard {
    pub remaining_secs: f32,
    pub total_secs: u32,
    pub last_label: String,
    /// When `true` (e.g. unit tests or headless screenshots), skips touching the OS clipboard.
    pub dry_run: bool,
}

impl Default for ClipboardGuard {
    fn default() -> Self {
        Self::new(20)
    }
}

impl ClipboardGuard {
    pub fn new(total_secs: u32) -> Self {
        Self {
            remaining_secs: 0.0,
            total_secs: total_secs.max(1),
            last_label: String::new(),
            dry_run: false,
        }
    }

    fn write_os_clipboard(&self, text: &str) {
        if self.dry_run {
            return;
        }
        if let Ok(mut cb) = arboard::Clipboard::new() {
            let _ = cb.set_text(text.to_owned());
        }
    }

    fn clear_os_clipboard(&self) {
        if self.dry_run {
            return;
        }
        if let Ok(mut cb) = arboard::Clipboard::new() {
            if cb.clear().is_err() {
                let _ = cb.set_text(String::new());
            }
        }
    }

    /// Copy a sensitive secret (password / private key) and arm the auto-clear timer.
    pub fn copy_secret(&mut self, secret: &str, clear_after_secs: u32) {
        self.write_os_clipboard(secret);
        let secs = clear_after_secs.max(1);
        self.total_secs = secs;
        self.remaining_secs = secs as f32;
        self.last_label = "已复制密码".to_owned();
    }

    /// Copy non-secret text (username, URL, Tox ID) without arming the secret wipe countdown.
    pub fn copy_plain(&mut self, text: &str, label: &str) {
        self.write_os_clipboard(text);
        self.remaining_secs = 0.0;
        self.last_label = label.to_owned();
    }

    /// Advance countdown by `dt_secs`. Clears the clipboard when it hits zero.
    /// Returns `true` while a countdown is still active (indicating repaint is needed).
    pub fn tick(&mut self, dt_secs: f32) -> bool {
        if self.remaining_secs <= 0.0 {
            return false;
        }
        self.remaining_secs -= dt_secs.max(0.0);
        if self.remaining_secs <= 0.0 {
            self.remaining_secs = 0.0;
            self.clear_os_clipboard();
            self.last_label.clear();
            false
        } else {
            true
        }
    }

    /// Immediately clear the OS clipboard and cancel any pending countdown.
    pub fn clear_now(&mut self) {
        self.clear_os_clipboard();
        self.remaining_secs = 0.0;
        self.last_label.clear();
    }

    /// Remaining seconds (rounded up) while a secret auto-clear timer is active.
    pub fn active_countdown_secs(&self) -> Option<u32> {
        if self.remaining_secs > 0.0 {
            Some(self.remaining_secs.ceil() as u32)
        } else {
            None
        }
    }
}

/// Persistent user preferences for KeyMesh.
#[derive(Debug, Clone)]
pub struct AppSettings {
    pub theme_mode: ThemeMode,
    pub auto_lock_minutes: u32,
    pub lock_on_os_lock: bool,
    pub clipboard_clear_secs: u32,
    pub global_hotkey: String,
    pub minimize_to_tray: bool,
    pub auto_start: bool,
    pub vault_file_path: PathBuf,
    pub layout_mode: LayoutViewportMode,
    pub tray_preview_variant: TrayPreviewVariant,
}

impl Default for AppSettings {
    fn default() -> Self {
        let vault_file_path = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("KeyMesh")
            .join("vault.kmv");

        Self {
            theme_mode: ThemeMode::Light,
            auto_lock_minutes: 15,
            lock_on_os_lock: true,
            clipboard_clear_secs: 20,
            global_hotkey: "Alt + Space".to_owned(),
            minimize_to_tray: true,
            auto_start: true,
            vault_file_path,
            layout_mode: LayoutViewportMode::Desktop,
            tray_preview_variant: TrayPreviewVariant::IncomingCallBar,
        }
    }
}

/// Convert a core `BadgeTone` into a UI `AvatarTone`.
#[inline]
pub const fn badge_tone_to_avatar_tone(tone: BadgeTone) -> AvatarTone {
    match tone {
        BadgeTone::Emerald => AvatarTone::Emerald,
        BadgeTone::Blue => AvatarTone::Blue,
        BadgeTone::Amber => AvatarTone::Amber,
        BadgeTone::Slate => AvatarTone::Slate,
        BadgeTone::Danger => AvatarTone::Danger,
    }
}

/// Complete mutable runtime state for the KeyMesh desktop & mobile preview shell.
#[derive(Debug, Clone)]
pub struct AppState {
    // Lock & onboarding
    pub locked: bool,
    pub first_run_onboarding: bool,
    pub master_password: String,
    pub lock_input: String,
    pub lock_confirm_input: String,
    pub lock_show_password: bool,
    pub lock_error: Option<String>,

    // Navigation
    pub active_tab: NavTab,
    pub settings_section: SettingsSection,

    // Vault
    pub vault: VaultStore,
    pub vault_filter: VaultFilter,
    pub vault_search: String,
    pub selected_record_id: Option<String>,
    pub editing_record: Option<VaultRecord>,
    pub creating_new_record: bool,
    pub detail_show_password: bool,
    pub delete_confirm_record_id: Option<String>,
    pub mobile_vault_detail_open: bool,
    pub mobile_pwgen_open: bool,

    // Password generator
    pub pwgen_config: PasswordGenConfig,
    pub pwgen_preview: String,

    // Quick Launcher overlay
    pub quick_launcher_open: bool,
    pub quick_launcher_query: String,
    pub quick_launcher_selected: usize,

    // Credential sharing modal
    pub share_credential_modal: Option<VaultRecord>,

    // P2P Identity & Messenger
    pub identity: ToxIdentity,
    pub messenger: MessengerEngine,
    pub mobile_chat_open: bool,
    pub chat_draft: String,
    pub tox_qr_modal_open: bool,
    pub add_friend_modal_open: bool,
    pub add_friend_tox_id: String,
    pub add_friend_msg: String,
    pub friend_requests_modal_open: bool,
    pub share_vault_picker_open: bool,

    // Voice & Device Mesh
    pub voice: VoiceEngine,
    pub mesh: DeviceMeshEngine,
    pub renaming_device: bool,
    pub rename_device_draft: String,
    pub unbind_confirm_device_id: Option<String>,
    pub pairing_modal_open: bool,

    // Settings UI toggles / modals
    pub show_stun_turn_advanced: bool,
    pub change_pw_modal_open: bool,

    // Clipboard & feedback
    pub clipboard: ClipboardGuard,
    pub status_toast: Option<(String, f32)>,
    pub settings: AppSettings,
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

impl AppState {
    /// Construct a clean production `AppState` with zero mock/demo data.
    ///
    /// - If `vault.kmv` does not exist yet, opens on the First-Run Create Master Password screen.
    /// - If `vault.kmv` already exists on disk, opens on the Master Password Unlock screen.
    pub fn new() -> Self {
        let settings = AppSettings::default();
        let vault_exists = settings.vault_file_path.exists();
        let pwgen_config = PasswordGenConfig::default();
        let pwgen_preview = generate_password(&pwgen_config);
        let clipboard = ClipboardGuard::new(settings.clipboard_clear_secs);
        let mesh = DeviceMeshEngine::new();
        let rename_device_draft = mesh.current_device_name.clone();

        Self {
            locked: true,
            first_run_onboarding: !vault_exists,
            master_password: String::new(),
            lock_input: String::new(),
            lock_confirm_input: String::new(),
            lock_show_password: false,
            lock_error: None,

            active_tab: NavTab::Vault,
            settings_section: SettingsSection::Security,

            vault: VaultStore::new(),
            vault_filter: VaultFilter::All,
            vault_search: String::new(),
            selected_record_id: None,
            editing_record: None,
            creating_new_record: false,
            detail_show_password: false,
            delete_confirm_record_id: None,
            mobile_vault_detail_open: false,
            mobile_pwgen_open: false,

            pwgen_config,
            pwgen_preview,

            quick_launcher_open: false,
            quick_launcher_query: String::new(),
            quick_launcher_selected: 0,

            share_credential_modal: None,

            identity: ToxIdentity::generate(),
            messenger: MessengerEngine::new(),
            mobile_chat_open: false,
            chat_draft: String::new(),
            tox_qr_modal_open: false,
            add_friend_modal_open: false,
            add_friend_tox_id: String::new(),
            add_friend_msg: String::new(),
            friend_requests_modal_open: false,
            share_vault_picker_open: false,

            voice: VoiceEngine::new(),
            mesh,
            renaming_device: false,
            rename_device_draft,
            unbind_confirm_device_id: None,
            pairing_modal_open: false,

            show_stun_turn_advanced: false,
            change_pw_modal_open: false,

            clipboard,
            status_toast: None,
            settings,
        }
    }

    /// Construct a seeded demo `AppState` (used exclusively by `--screenshot` / `--preset` and tests).
    pub fn seeded_demo() -> Self {
        let vault = VaultStore::seeded_demo();
        let selected_record_id = vault.records.first().map(|r| r.id.clone());
        let pwgen_config = PasswordGenConfig::default();
        let pwgen_preview = generate_password(&pwgen_config);
        let settings = AppSettings::default();
        let clipboard = ClipboardGuard::new(settings.clipboard_clear_secs);
        let mesh = DeviceMeshEngine::seeded_demo();
        let rename_device_draft = mesh.current_device_name.clone();

        Self {
            locked: false,
            first_run_onboarding: false,
            master_password: "keymesh-demo".to_owned(),
            lock_input: String::new(),
            lock_confirm_input: String::new(),
            lock_show_password: false,
            lock_error: None,

            active_tab: NavTab::Vault,
            settings_section: SettingsSection::Security,

            vault,
            vault_filter: VaultFilter::All,
            vault_search: String::new(),
            selected_record_id,
            editing_record: None,
            creating_new_record: false,
            detail_show_password: false,
            delete_confirm_record_id: None,
            mobile_vault_detail_open: false,
            mobile_pwgen_open: false,

            pwgen_config,
            pwgen_preview,

            quick_launcher_open: false,
            quick_launcher_query: String::new(),
            quick_launcher_selected: 0,

            share_credential_modal: None,

            identity: ToxIdentity::generate(),
            messenger: MessengerEngine::seeded_demo(),
            mobile_chat_open: false,
            chat_draft: String::new(),
            tox_qr_modal_open: false,
            add_friend_modal_open: false,
            add_friend_tox_id: String::new(),
            add_friend_msg: String::new(),
            friend_requests_modal_open: false,
            share_vault_picker_open: false,

            voice: VoiceEngine::new(),
            mesh,
            renaming_device: false,
            rename_device_draft,
            unbind_confirm_device_id: None,
            pairing_modal_open: false,

            show_stun_turn_advanced: false,
            change_pw_modal_open: false,

            clipboard,
            status_toast: None,
            settings,
        }
    }

    /// Return the currently selected vault record, if any.
    pub fn selected_record(&self) -> Option<&VaultRecord> {
        let id = self.selected_record_id.as_deref()?;
        self.vault.get(id)
    }

    /// Regenerate `pwgen_preview` using the current `pwgen_config`.
    pub fn regenerate_password_preview(&mut self) {
        self.pwgen_preview = generate_password(&self.pwgen_config);
    }

    /// Copy a sensitive secret to the clipboard and arm the auto-clear timer.
    pub fn copy_secret_with_autoclear(&mut self, secret: &str, label: &str) {
        let secs = self.settings.clipboard_clear_secs.max(1);
        self.clipboard.copy_secret(secret, secs);
        if !label.trim().is_empty() {
            self.clipboard.last_label = label.to_owned();
        }
    }

    /// Copy plain text (username, URL, Tox ID) and display a short confirmation toast.
    pub fn copy_plain(&mut self, text: &str, label: &str) {
        self.clipboard.copy_plain(text, label);
        self.show_toast(format!("已复制 {}", label));
    }

    /// Open a URL in the system default browser (gracefully handles invalid/missing schemes).
    pub fn open_url(&mut self, url: &str) {
        let trimmed = url.trim();
        if trimmed.is_empty() {
            self.show_toast("链接为空，无法打开");
            return;
        }
        let target = if trimmed.contains("://") {
            trimmed.to_owned()
        } else {
            format!("https://{trimmed}")
        };
        match open::that_detached(&target) {
            Ok(()) => self.show_toast("已在默认浏览器打开链接"),
            Err(err) => self.show_toast(format!("无法打开链接: {err}")),
        }
    }

    /// Import a credential received via P2P chat into the local vault and return its record ID.
    pub fn save_shared_credential_to_vault(&mut self, payload: &SharedCredentialPayload) -> String {
        let badge_char = VaultRecord::derive_badge_char(&payload.title);
        let record = VaultRecord {
            id: String::new(),
            title: payload.title.clone(),
            badge_char,
            badge_tone: BadgeTone::Blue,
            url: payload.url.clone(),
            username: payload.username.clone(),
            password: payload.password.clone(),
            tags: payload.tags.clone(),
            favorite: false,
            notes: payload.notes.clone(),
            custom_fields: Vec::new(),
            updated_at: "刚刚".to_owned(),
            last_opened_epoch: 0,
        };
        let id = self.vault.upsert(record);
        self.selected_record_id = Some(id.clone());
        if !self.master_password.is_empty() && !self.clipboard.dry_run {
            let _ = self.save_vault_to_disk();
        }
        self.show_toast(format!("已将「{}」保存到保险库", payload.title));
        id
    }

    /// Lock the vault immediately, wiping sensitive UI buffers and clearing the clipboard.
    pub fn lock_now(&mut self) {
        self.locked = true;
        self.lock_input.clear();
        self.lock_confirm_input.clear();
        self.lock_show_password = false;
        self.lock_error = None;
        self.detail_show_password = false;
        self.close_transient_overlays();
        self.clipboard.clear_now();
    }

    /// Attempt to unlock (or complete first-run onboarding) with `self.lock_input`.
    pub fn try_unlock(&mut self) -> bool {
        if self.first_run_onboarding {
            if self.lock_input.is_empty() {
                self.lock_error = Some("请输入主密码".to_owned());
                return false;
            }
            if self.lock_input.chars().count() < 6 {
                self.lock_error = Some("主密码长度至少 6 位".to_owned());
                return false;
            }
            if self.lock_input != self.lock_confirm_input {
                self.lock_error = Some("两次输入的主密码不一致".to_owned());
                return false;
            }
            self.master_password = self.lock_input.clone();
            if !self.clipboard.dry_run {
                if let Err(err) = self.save_vault_to_disk() {
                    self.master_password.clear();
                    self.lock_error = Some(format!("初始化本地加密保险库失败: {err}"));
                    return false;
                }
            }
            self.first_run_onboarding = false;
            self.locked = false;
            self.lock_input.clear();
            self.lock_confirm_input.clear();
            self.lock_show_password = false;
            self.lock_error = None;
            self.show_toast("主密码已创建，本地加密保险库已就绪");
            return true;
        }

        if !self.master_password.is_empty() && self.lock_input == self.master_password {
            self.locked = false;
            self.lock_input.clear();
            self.lock_show_password = false;
            self.lock_error = None;
            return true;
        }

        // Unlock existing on-disk encrypted vault file.
        if self.settings.vault_file_path.exists() {
            if let Ok(loaded) = VaultStore::load_encrypted(&self.settings.vault_file_path, &self.lock_input) {
                self.vault = loaded;
                self.selected_record_id = self.vault.records.first().map(|r| r.id.clone());
                self.master_password = self.lock_input.clone();
                self.locked = false;
                self.lock_input.clear();
                self.lock_show_password = false;
                self.lock_error = None;
                return true;
            }
        }

        self.lock_error = Some("主密码错误，无法解密本地保险库".to_owned());
        false
    }

    /// Save the current vault store encrypted to `settings.vault_file_path`.
    pub fn save_vault_to_disk(&self) -> Result<(), VaultError> {
        self.vault.save_encrypted(&self.settings.vault_file_path, &self.master_password)
    }

    /// Show a non-blocking status toast for 3 seconds.
    pub fn show_toast(&mut self, message: impl Into<String>) {
        self.status_toast = Some((message.into(), 3.0));
    }

    /// Toggle between Dark and Light modes.
    pub fn toggle_theme(&mut self) {
        self.settings.theme_mode = match self.settings.theme_mode {
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark | ThemeMode::System => ThemeMode::Light,
        };
    }

    /// Close transient popups/modals (triggered by `Esc` or `lock_now`).
    pub fn close_transient_overlays(&mut self) {
        self.quick_launcher_open = false;
        self.share_credential_modal = None;
        self.delete_confirm_record_id = None;
        self.tox_qr_modal_open = false;
        self.add_friend_modal_open = false;
        self.friend_requests_modal_open = false;
        self.share_vault_picker_open = false;
        self.unbind_confirm_device_id = None;
        self.pairing_modal_open = false;
        self.change_pw_modal_open = false;
    }

    /// Returns `true` if any messenger file transfer is currently transferring.
    fn has_active_transfers(&self) -> bool {
        self.messenger.friends.iter().any(|f| {
            f.messages.iter().any(|m| {
                matches!(
                    m.kind,
                    MessageKind::FileTransfer(ref ft)
                        if matches!(ft.status, TransferStatus::Transferring { .. })
                )
            })
        })
    }

    /// Returns `true` if any paired device is currently syncing.
    fn has_active_device_sync(&self) -> bool {
        self.mesh
            .devices
            .iter()
            .any(|d| matches!(d.sync_state, SyncState::Syncing { .. }))
    }

    /// Advance active timers/simulations by `dt_secs`.
    ///
    /// Returns `true` ONLY when an active timer, call, transfer, sync, or toast requires
    /// another repaint — ensuring zero idle CPU usage when nothing is animating.
    pub fn tick(&mut self, dt_secs: f32) -> bool {
        let dt = dt_secs.clamp(0.0, 1.0);
        let mut needs_repaint = false;

        // 1. Clipboard secret auto-clear countdown
        if self.clipboard.tick(dt) {
            needs_repaint = true;
        }

        // 2. Transient status toast
        if let Some((_, ref mut ttl)) = self.status_toast {
            *ttl -= dt;
            if *ttl <= 0.0 {
                self.status_toast = None;
            } else {
                needs_repaint = true;
            }
        }

        // 3. Active voice call timer / latency readout
        if matches!(self.voice.phase, CallPhase::Active { .. }) {
            self.voice.tick(dt as f64);
            needs_repaint = true;
        }

        // 4. Active P2P file transfers
        if self.has_active_transfers() {
            self.messenger.tick_transfers(dt as f64);
            if self.has_active_transfers() {
                needs_repaint = true;
            }
        }

        // 5. Device sync & pairing QR countdown
        let pairing_visible = (self.active_tab == NavTab::Devices || self.pairing_modal_open)
            && !self.mesh.pairing.is_expired();
        let syncing = self.has_active_device_sync();
        if syncing || pairing_visible {
            self.mesh.tick(dt as f64);
            if self.has_active_device_sync()
                || ((self.active_tab == NavTab::Devices || self.pairing_modal_open)
                    && !self.mesh.pairing.is_expired())
            {
                needs_repaint = true;
            }
        }

        needs_repaint
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clipboard_guard_countdown_clears_when_elapsed() {
        let mut guard = ClipboardGuard::new(20);
        guard.dry_run = true;
        assert_eq!(guard.active_countdown_secs(), None);

        guard.copy_secret("TopSecret!99", 10);
        assert_eq!(guard.active_countdown_secs(), Some(10));

        assert!(guard.tick(4.2));
        assert_eq!(guard.active_countdown_secs(), Some(6));

        assert!(!guard.tick(6.0));
        assert_eq!(guard.active_countdown_secs(), None);
        assert!(guard.last_label.is_empty());
    }

    #[test]
    fn clipboard_guard_copy_plain_does_not_arm_countdown() {
        let mut guard = ClipboardGuard::new(20);
        guard.dry_run = true;
        guard.copy_plain("ops_admin", "用户名");
        assert_eq!(guard.active_countdown_secs(), None);
        assert_eq!(guard.last_label, "用户名");
    }

    #[test]
    fn production_state_has_no_demo_data() {
        let state = AppState::new();
        assert!(state.locked);
        assert!(state.master_password.is_empty());
        assert_eq!(state.vault.count_total(), 0);
        assert!(state.messenger.friends.is_empty());
        assert!(state.messenger.friend_requests.is_empty());
        assert!(state.mesh.devices.is_empty());
    }

    #[test]
    fn app_state_lock_and_unlock_flow() {
        let mut state = AppState::seeded_demo();
        state.clipboard.dry_run = true;
        assert!(!state.locked);

        state.copy_secret_with_autoclear("secret", "密码");
        assert!(state.clipboard.active_countdown_secs().is_some());

        state.lock_now();
        assert!(state.locked);
        assert_eq!(state.clipboard.active_countdown_secs(), None);

        state.lock_input = "wrong".into();
        assert!(!state.try_unlock());
        assert!(state.locked);
        assert!(state.lock_error.is_some());

        state.lock_input = "keymesh-demo".into();
        assert!(state.try_unlock());
        assert!(!state.locked);
        assert!(state.lock_error.is_none());
    }

    #[test]
    fn save_shared_credential_appends_to_vault() {
        let mut state = AppState::new();
        state.clipboard.dry_run = true;
        let before = state.vault.count_total();
        let payload = SharedCredentialPayload {
            title: "测试共享凭证".into(),
            url: "https://internal.example.com".into(),
            username: "shared_ops".into(),
            password: "Sh@red2026!".into(),
            tags: vec!["内网系统".into()],
            notes: "测试备注".into(),
        };
        let id = state.save_shared_credential_to_vault(&payload);
        assert_eq!(state.vault.count_total(), before + 1);
        assert_eq!(state.selected_record_id.as_deref(), Some(id.as_str()));
        assert_eq!(state.vault.get(&id).unwrap().username, "shared_ops");
    }

    #[test]
    fn tick_returns_false_when_completely_idle() {
        let mut state = AppState::new();
        state.clipboard.dry_run = true;
        state.active_tab = NavTab::Vault;
        assert!(!state.tick(0.25));
    }
}
