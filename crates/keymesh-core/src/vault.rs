//! Encrypted credential vault: data model, demo seed data, fuzzy search, CRUD, and encrypted persistence.

use std::path::Path;

use chrono::{Local, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use zeroize::{Zeroize, Zeroizing};

use crate::crypto::{decrypt_bytes, encrypt_bytes, CryptoError, EncryptedEnvelope};

#[derive(Debug, thiserror::Error)]
pub enum VaultError {
    #[error("crypto error: {0}")]
    Crypto(#[from] CryptoError),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("serialization error: {0}")]
    Json(#[from] serde_json::Error),
}

impl VaultError {
    /// Returns true if decryption failed due to a wrong password or corrupted ciphertext.
    pub fn is_wrong_password(&self) -> bool {
        matches!(self, VaultError::Crypto(CryptoError::Auth))
    }
}

/// Accent color tone used for record avatar badges and tag group indicators.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BadgeTone {
    Emerald,
    Blue,
    Amber,
    Slate,
    Danger,
}

impl Default for BadgeTone {
    fn default() -> Self {
        BadgeTone::Blue
    }
}

/// Optional user-defined key-value pair attached to a vault record.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, Zeroize)]
pub struct CustomField {
    pub key: String,
    pub value: String,
}

impl CustomField {
    pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self { key: key.into(), value: value.into() }
    }
}

/// Single link/account/password entry in the vault.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, Zeroize)]
pub struct VaultRecord {
    pub id: String,
    pub title: String,
    pub badge_char: String,
    #[zeroize(skip)]
    pub badge_tone: BadgeTone,
    pub url: String,
    pub username: String,
    pub password: String,
    pub tags: Vec<String>,
    #[zeroize(skip)]
    pub favorite: bool,
    pub notes: String,
    pub custom_fields: Vec<CustomField>,
    pub updated_at: String,
    #[zeroize(skip)]
    pub last_opened_epoch: i64,
}

impl VaultRecord {
    /// Display-friendly host/summary portion of `url` (strips `https://` or `http://`).
    pub fn url_summary(&self) -> &str {
        self.url
            .strip_prefix("https://")
            .or_else(|| self.url.strip_prefix("http://"))
            .unwrap_or(&self.url)
    }

    /// Derive a single-character badge glyph from `title` when `badge_char` is empty.
    pub fn derive_badge_char(title: &str) -> String {
        title
            .trim()
            .chars()
            .next()
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_else(|| "K".to_string())
    }
}

/// Named tag category shown in the sidebar with its indicator color.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TagGroup {
    pub name: String,
    pub tone: BadgeTone,
}

impl TagGroup {
    pub fn new(name: impl Into<String>, tone: BadgeTone) -> Self {
        Self { name: name.into(), tone }
    }
}

/// Sidebar filter selection.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum VaultFilter {
    #[default]
    All,
    Favorites,
    Recent,
    Tag(String),
}

/// In-memory vault store holding records and tag groups, serializable to encrypted envelopes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultStore {
    pub records: Vec<VaultRecord>,
    pub tag_groups: Vec<TagGroup>,
}

impl Default for VaultStore {
    fn default() -> Self {
        Self::new()
    }
}

impl VaultStore {
    /// Default 5 sidebar tag groups matching the KeyMesh design system.
    pub fn default_tag_groups() -> Vec<TagGroup> {
        vec![
            TagGroup::new("云服务器", BadgeTone::Emerald),
            TagGroup::new("开发平台", BadgeTone::Blue),
            TagGroup::new("财务银行", BadgeTone::Amber),
            TagGroup::new("内网系统", BadgeTone::Danger),
            TagGroup::new("个人常用", BadgeTone::Slate),
        ]
    }

    /// Empty vault with default tag groups.
    pub fn new() -> Self {
        Self { records: Vec::new(), tag_groups: Self::default_tag_groups() }
    }

    /// Realistic 11-record demo dataset matching `keymesh_d1` and `quick_launcher`.
    pub fn seeded_demo() -> Self {
        let records = vec![
            VaultRecord {
                id: "aliyun-ecs".into(),
                title: "生产环境阿里云控制台".into(),
                badge_char: "阿".into(),
                badge_tone: BadgeTone::Emerald,
                url: "https://ecs.console.aliyun.com".into(),
                username: "ops_admin".into(),
                password: "Al!yUn#2026$Ops".into(),
                tags: vec!["云服务器".into(), "生产环境".into()],
                favorite: true,
                notes: "仅限办公网 VPN 访问，每月轮换一次密码。".into(),
                custom_fields: vec![
                    CustomField::new("SSH 端口", "22022"),
                    CustomField::new("区域", "cn-hangzhou"),
                ],
                updated_at: "10 分钟前".into(),
                last_opened_epoch: 1_770_001_100,
            },
            VaultRecord {
                id: "github-main".into(),
                title: "GitHub 主账号".into(),
                badge_char: "G".into(),
                badge_tone: BadgeTone::Blue,
                url: "https://github.com".into(),
                username: "dev_lin".into(),
                password: "Gh_9xK!mP2vL8qR".into(),
                tags: vec!["开发平台".into(), "个人常用".into()],
                favorite: true,
                notes: "已开启硬件安全密钥 2FA，备用恢复码保存在离线加密盘。".into(),
                custom_fields: vec![CustomField::new("SSH Key", "ed25519-workstation")],
                updated_at: "2 小时前".into(),
                last_opened_epoch: 1_770_001_000,
            },
            VaultRecord {
                id: "corp-gitlab".into(),
                title: "公司内部 GitLab".into(),
                badge_char: "L".into(),
                badge_tone: BadgeTone::Amber,
                url: "https://git.internal.corp".into(),
                username: "lin.wei".into(),
                password: "CorpGit#8821!Lw".into(),
                tags: vec!["开发平台".into(), "内网系统".into()],
                favorite: false,
                notes: "需先连接公司 WireGuard 内网隧道后访问。".into(),
                custom_fields: vec![CustomField::new("Access Token 过期", "2026-12-31")],
                updated_at: "昨天 18:20".into(),
                last_opened_epoch: 1_770_000_900,
            },
            VaultRecord {
                id: "cloudflare-dns".into(),
                title: "Cloudflare DNS 管理".into(),
                badge_char: "C".into(),
                badge_tone: BadgeTone::Amber,
                url: "https://dash.cloudflare.com".into(),
                username: "admin@domain.io".into(),
                password: "Cf_Dns@4492#Sec".into(),
                tags: vec!["云服务器".into(), "开发平台".into()],
                favorite: true,
                notes: "托管主域名 DNS 解析与 Zero Trust 访问策略。".into(),
                custom_fields: vec![CustomField::new("Account ID", "cf-94a21b8e")],
                updated_at: "3 天前".into(),
                last_opened_epoch: 1_770_000_800,
            },
            VaultRecord {
                id: "home-nas".into(),
                title: "家庭 NAS 管理后台".into(),
                badge_char: "家".into(),
                badge_tone: BadgeTone::Slate,
                url: "http://192.168.1.100:5000".into(),
                username: "home_root".into(),
                password: "NasHome#7710!Vx".into(),
                tags: vec!["内网系统".into(), "个人常用".into()],
                favorite: false,
                notes: "Synology DSM 7.2，仅限家庭局域网访问。".into(),
                custom_fields: vec![CustomField::new("SMB 地址", r"\\192.168.1.100\vault")],
                updated_at: "5 天前".into(),
                last_opened_epoch: 1_770_000_700,
            },
            VaultRecord {
                id: "openai-api".into(),
                title: "OpenAI API 控制台".into(),
                badge_char: "O".into(),
                badge_tone: BadgeTone::Emerald,
                url: "https://platform.openai.com".into(),
                username: "billing@studio.dev".into(),
                password: "Oai_Billing$901".into(),
                tags: vec!["开发平台".into(), "财务银行".into()],
                favorite: false,
                notes: "API 账单月度限额 $100，已禁用超额自动扣费。".into(),
                custom_fields: vec![CustomField::new("Org ID", "org-keymesh-studio")],
                updated_at: "1 周前".into(),
                last_opened_epoch: 1_770_000_600,
            },
            VaultRecord {
                id: "staging-db".into(),
                title: "测试环境数据库面板".into(),
                badge_char: "数".into(),
                badge_tone: BadgeTone::Blue,
                url: "https://db-staging.internal:8080".into(),
                username: "readonly_qa".into(),
                password: "Qa_ReadOnly#3306".into(),
                tags: vec!["内网系统".into(), "开发平台".into()],
                favorite: false,
                notes: "只读 QA 权限，仅供联调与排查使用。".into(),
                custom_fields: vec![CustomField::new("实例", "pg-staging-01:5432")],
                updated_at: "2 周前".into(),
                last_opened_epoch: 1_770_000_500,
            },
            VaultRecord {
                id: "aliyun-oss".into(),
                title: "阿里云 OSS 对象存储".into(),
                badge_char: "O".into(),
                badge_tone: BadgeTone::Blue,
                url: "https://oss.console.aliyun.com".into(),
                username: "storage_bot".into(),
                password: "Oss_Bot#6142$Ali".into(),
                tags: vec!["云服务器".into()],
                favorite: false,
                notes: "静态资源与加密归档 Bucket，已开启对象版本控制。".into(),
                custom_fields: vec![
                    CustomField::new("Bucket", "km-archive-hz"),
                    CustomField::new("Endpoint", "oss-cn-hangzhou.aliyuncs.com"),
                ],
                updated_at: "3 天前".into(),
                last_opened_epoch: 1_770_000_400,
            },
            VaultRecord {
                id: "aliexpress-seller".into(),
                title: "AliExpress 商家后台".into(),
                badge_char: "A".into(),
                badge_tone: BadgeTone::Amber,
                url: "https://seller.aliexpress.com".into(),
                username: "store_cn".into(),
                password: "AliEx@Store9527!".into(),
                tags: vec!["财务银行".into(), "个人常用".into()],
                favorite: false,
                notes: "跨境店铺结算与订单管理后台。".into(),
                custom_fields: vec![CustomField::new("店铺编号", "CN-88241")],
                updated_at: "1 周前".into(),
                last_opened_epoch: 1_770_000_300,
            },
            VaultRecord {
                id: "aliyun-test-ssh".into(),
                title: "阿里云测试服务器 SSH".into(),
                badge_char: "S".into(),
                badge_tone: BadgeTone::Slate,
                url: "ssh://root@47.98.12.34:22022".into(),
                username: "root".into(),
                password: "Ssh_AliTest#9904".into(),
                tags: vec!["云服务器".into(), "内网系统".into()],
                favorite: false,
                notes: "阿里云华东 1 测试节点 (aliyun staging)，优先使用 SSH 密钥登录。".into(),
                custom_fields: vec![
                    CustomField::new("公网 IP", "47.98.12.34"),
                    CustomField::new("端口", "22022"),
                ],
                updated_at: "4 天前".into(),
                last_opened_epoch: 1_770_000_200,
            },
            VaultRecord {
                id: "alipay-merchant".into(),
                title: "Alipay 企业商户平台".into(),
                badge_char: "支".into(),
                badge_tone: BadgeTone::Blue,
                url: "https://b.alipay.com".into(),
                username: "finance@corp.cn".into(),
                password: "AliPay#Biz2026$".into(),
                tags: vec!["财务银行".into()],
                favorite: false,
                notes: "企业收款对账与发票开具，大额转账需配合数字证书。".into(),
                custom_fields: vec![CustomField::new("商户号", "2088102199887766")],
                updated_at: "6 天前".into(),
                last_opened_epoch: 1_770_000_100,
            },
        ];

        Self { records, tag_groups: Self::default_tag_groups() }
    }

    /// Lookup record by id.
    pub fn get(&self, id: &str) -> Option<&VaultRecord> {
        self.records.iter().find(|r| r.id == id)
    }

    /// Mutable lookup by id.
    pub fn get_mut(&mut self, id: &str) -> Option<&mut VaultRecord> {
        self.records.iter_mut().find(|r| r.id == id)
    }

    /// Insert a new record or update an existing one with the same `id`.
    /// Generates a UUID if `id` is empty, derives `badge_char` if empty, and stamps `updated_at`.
    /// Returns the record's `id`.
    pub fn upsert(&mut self, mut record: VaultRecord) -> String {
        if record.id.trim().is_empty() {
            record.id = Uuid::new_v4().to_string();
        }
        if record.badge_char.trim().is_empty() {
            record.badge_char = VaultRecord::derive_badge_char(&record.title);
        }
        record.updated_at = Local::now().format("%Y-%m-%d %H:%M").to_string();
        let id = record.id.clone();
        if let Some(existing) = self.records.iter_mut().find(|r| r.id == id) {
            *existing = record;
        } else {
            self.records.insert(0, record);
        }
        id
    }

    /// Delete record by id. Returns true if a record was removed.
    pub fn delete(&mut self, id: &str) -> bool {
        let before = self.records.len();
        self.records.retain(|r| r.id != id);
        self.records.len() != before
    }

    /// Toggle favorite flag for `id`. Returns the new favorite state, or `None` if not found.
    pub fn toggle_favorite(&mut self, id: &str) -> Option<bool> {
        let rec = self.get_mut(id)?;
        rec.favorite = !rec.favorite;
        Some(rec.favorite)
    }

    /// Record that `id` was just opened, updating `last_opened_epoch` to now (UTC seconds).
    pub fn mark_opened(&mut self, id: &str) -> Option<i64> {
        let now = Utc::now().timestamp();
        let rec = self.get_mut(id)?;
        rec.last_opened_epoch = now;
        Some(now)
    }

    /// Add a tag group if one with the same name does not already exist.
    pub fn add_tag_group(&mut self, name: impl Into<String>, tone: BadgeTone) {
        let name = name.into();
        if !name.trim().is_empty() && !self.tag_groups.iter().any(|g| g.name == name) {
            self.tag_groups.push(TagGroup::new(name, tone));
        }
    }

    /// Filter and search records (case-insensitive substring + fuzzy subsequence across
    /// title, url, username, tags, notes, and custom fields).
    pub fn search(&self, filter: &VaultFilter, query: &str) -> Vec<&VaultRecord> {
        let mut filtered: Vec<&VaultRecord> = self
            .records
            .iter()
            .filter(|r| match filter {
                VaultFilter::All => true,
                VaultFilter::Favorites => r.favorite,
                VaultFilter::Recent => r.last_opened_epoch > 0,
                VaultFilter::Tag(tag) => r.tags.iter().any(|t| t == tag),
            })
            .collect();

        let trimmed = query.trim();
        if trimmed.is_empty() {
            if matches!(filter, VaultFilter::Recent) {
                filtered.sort_by(|a, b| b.last_opened_epoch.cmp(&a.last_opened_epoch));
            }
            return filtered;
        }

        let tokens: Vec<String> = trimmed
            .split_whitespace()
            .map(|t| t.to_lowercase())
            .filter(|t| !t.is_empty())
            .collect();

        let mut scored: Vec<(i32, usize, &VaultRecord)> = filtered
            .into_iter()
            .enumerate()
            .filter_map(|(idx, rec)| {
                let mut total_score = 0i32;
                for tok in &tokens {
                    let s = score_record(rec, tok)?;
                    total_score += s;
                }
                if rec.favorite {
                    total_score += 5;
                }
                Some((total_score, idx, rec))
            })
            .collect();

        // Sort highest score first; tie-break by original order.
        scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        scored.into_iter().map(|(_, _, r)| r).collect()
    }

    /// Total number of records in the vault.
    pub fn count_total(&self) -> usize {
        self.records.len()
    }

    /// Number of favorited records.
    pub fn count_favorites(&self) -> usize {
        self.records.iter().filter(|r| r.favorite).count()
    }

    /// Number of records with a recorded open timestamp.
    pub fn count_recent(&self) -> usize {
        self.records.iter().filter(|r| r.last_opened_epoch > 0).count()
    }

    /// Number of records carrying the given tag.
    pub fn count_by_tag(&self, tag: &str) -> usize {
        self.records.iter().filter(|r| r.tags.iter().any(|t| t == tag)).count()
    }

    /// Convenience list of `(tag_group, record_count)`.
    pub fn tag_counts(&self) -> Vec<(&TagGroup, usize)> {
        self.tag_groups
            .iter()
            .map(|g| (g, self.count_by_tag(&g.name)))
            .collect()
    }

    /// Encrypt the vault into an `EncryptedEnvelope` serialized as UTF-8 JSON bytes.
    pub fn export_backup_bytes(&self, password: &str) -> Result<Vec<u8>, VaultError> {
        let plaintext = Zeroizing::new(serde_json::to_vec(self)?);
        let env = encrypt_bytes(&plaintext, password)?;
        let json = env.to_json_pretty()?;
        Ok(json.into_bytes())
    }

    /// Decrypt and deserialize a vault from backup bytes created by `export_backup_bytes` or `save_encrypted`.
    pub fn import_backup_bytes(bytes: &[u8], password: &str) -> Result<Self, VaultError> {
        let env = EncryptedEnvelope::from_json_bytes(bytes)?;
        let plaintext = Zeroizing::new(decrypt_bytes(&env, password)?);
        let store: VaultStore = serde_json::from_slice(&plaintext)?;
        Ok(store)
    }

    /// Save the vault encrypted to `path` (creating parent directories if necessary).
    pub fn save_encrypted(&self, path: impl AsRef<Path>, password: &str) -> Result<(), VaultError> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let bytes = self.export_backup_bytes(password)?;
        std::fs::write(path, bytes)?;
        Ok(())
    }

    /// Load and decrypt a vault from `path`.
    pub fn load_encrypted(path: impl AsRef<Path>, password: &str) -> Result<Self, VaultError> {
        let bytes = std::fs::read(path.as_ref())?;
        Self::import_backup_bytes(&bytes, password)
    }
}

/// Score a single record against a lowercased query token; returns `None` if no field matches.
fn score_record(rec: &VaultRecord, token: &str) -> Option<i32> {
    let mut best: Option<i32> = None;
    let mut consider = |field: &str, weight: i32| {
        if let Some(s) = match_field(field, token, weight) {
            best = Some(best.map_or(s, |cur| cur.max(s)));
        }
    };

    consider(&rec.title, 100);
    consider(&rec.url, 85);
    consider(&rec.username, 75);
    for tag in &rec.tags {
        consider(tag, 70);
    }
    consider(&rec.notes, 50);
    for cf in &rec.custom_fields {
        consider(&cf.key, 40);
        consider(&cf.value, 40);
    }
    best
}

/// Case-insensitive substring match (high score) or tight fuzzy subsequence match (lower score).
fn match_field(field: &str, token: &str, weight: i32) -> Option<i32> {
    if field.is_empty() || token.is_empty() {
        return None;
    }
    let hay = field.to_lowercase();
    if hay == token {
        return Some(weight + 50);
    }
    if hay.starts_with(token) {
        return Some(weight + 35);
    }
    if let Some(pos) = hay.find(token) {
        let boundary_bonus = if pos == 0
            || hay[..pos]
                .chars()
                .next_back()
                .map(|c| !c.is_alphanumeric())
                .unwrap_or(false)
        {
            20
        } else {
            10
        };
        return Some(weight + boundary_bonus);
    }

    // Tight fuzzy subsequence match for tokens of length >= 2 (e.g. "ghub" -> "github", "alyn" -> "aliyun").
    let q_chars: Vec<char> = token.chars().collect();
    if q_chars.len() < 2 {
        return None;
    }
    let h_chars: Vec<char> = hay.chars().collect();
    let max_gap = 4usize;

    let mut qi = 0usize;
    let mut prev_pos: Option<usize> = None;
    let mut total_gap = 0usize;
    for (hi, &hc) in h_chars.iter().enumerate() {
        if hc == q_chars[qi] {
            if let Some(p) = prev_pos {
                let gap = hi - p - 1;
                if gap > max_gap {
                    // Restart search if the first char appears again later.
                    if hc == q_chars[0] {
                        qi = 1;
                        prev_pos = Some(hi);
                        total_gap = 0;
                    }
                    continue;
                }
                total_gap += gap;
            }
            prev_pos = Some(hi);
            qi += 1;
            if qi == q_chars.len() {
                let penalty = (total_gap as i32) * 3;
                return Some((weight / 2 - penalty).max(1));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_demo_counts_and_fields() {
        let store = VaultStore::seeded_demo();
        assert_eq!(store.count_total(), 11);
        assert_eq!(store.tag_groups.len(), 5);
        assert_eq!(store.count_favorites(), 3);
        assert_eq!(store.count_by_tag("云服务器"), 4);

        let ecs = store.get("aliyun-ecs").expect("aliyun-ecs");
        assert_eq!(ecs.title, "生产环境阿里云控制台");
        assert_eq!(ecs.username, "ops_admin");
        assert!(ecs.favorite);
        assert_eq!(ecs.notes, "仅限办公网 VPN 访问，每月轮换一次密码。");
        assert_eq!(ecs.custom_fields.len(), 2);
        assert_eq!(ecs.custom_fields[0], CustomField::new("SSH 端口", "22022"));
        assert_eq!(ecs.custom_fields[1], CustomField::new("区域", "cn-hangzhou"));
    }

    #[test]
    fn fuzzy_and_substring_search_ali() {
        let store = VaultStore::seeded_demo();
        let hits = store.search(&VaultFilter::All, "ali");
        let ids: Vec<&str> = hits.iter().map(|r| r.id.as_str()).collect();
        assert!(ids.contains(&"aliyun-ecs"), "missing aliyun-ecs: {ids:?}");
        assert!(ids.contains(&"aliyun-oss"), "missing aliyun-oss: {ids:?}");
        assert!(ids.contains(&"aliexpress-seller"), "missing aliexpress-seller: {ids:?}");
        assert!(ids.contains(&"aliyun-test-ssh"), "missing aliyun-test-ssh: {ids:?}");
        assert!(ids.contains(&"alipay-merchant"), "missing alipay-merchant: {ids:?}");
        assert_eq!(ids.len(), 5, "expected exact 5 Alibaba/Alipay/AliExpress hits, got {ids:?}");

        // Fuzzy subsequence match: "ghub" -> GitHub, "cflare" -> Cloudflare.
        let ghub = store.search(&VaultFilter::All, "ghub");
        assert!(ghub.iter().any(|r| r.id == "github-main"));
        let cflare = store.search(&VaultFilter::All, "cflare");
        assert!(cflare.iter().any(|r| r.id == "cloudflare-dns"));

        // Filter by Favorites & Tag.
        let favs = store.search(&VaultFilter::Favorites, "");
        assert_eq!(favs.len(), 3);
        let finance = store.search(&VaultFilter::Tag("财务银行".into()), "");
        assert!(finance.iter().any(|r| r.id == "alipay-merchant"));
    }

    #[test]
    fn crud_operations() {
        let mut store = VaultStore::seeded_demo();
        let id = store.upsert(VaultRecord {
            title: "测试站点".into(),
            url: "https://example.org".into(),
            username: "alice".into(),
            password: "secret".into(),
            tags: vec!["个人常用".into()],
            ..Default::default()
        });
        assert_eq!(store.count_total(), 12);
        assert_eq!(store.get(&id).unwrap().badge_char, "测");
        assert_eq!(store.toggle_favorite(&id), Some(true));
        assert!(store.get(&id).unwrap().favorite);
        let ts = store.mark_opened(&id).unwrap();
        assert!(ts > 0);
        assert!(store.delete(&id));
        assert!(!store.delete(&id));
        assert_eq!(store.count_total(), 11);
    }

    #[test]
    fn encrypted_file_and_backup_roundtrip() {
        let store = VaultStore::seeded_demo();
        let dir = std::env::temp_dir().join(format!("keymesh_test_{}", Uuid::new_v4()));
        let file = dir.join("vault.kmv");

        store.save_encrypted(&file, "MasterPass#2026").unwrap();
        let loaded = VaultStore::load_encrypted(&file, "MasterPass#2026").unwrap();
        assert_eq!(loaded, store);

        let err = VaultStore::load_encrypted(&file, "WrongPass").unwrap_err();
        assert!(err.is_wrong_password());

        let backup = store.export_backup_bytes("BackupPass!99").unwrap();
        let restored = VaultStore::import_backup_bytes(&backup, "BackupPass!99").unwrap();
        assert_eq!(restored, store);
        assert!(VaultStore::import_backup_bytes(&backup, "Nope").unwrap_err().is_wrong_password());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
