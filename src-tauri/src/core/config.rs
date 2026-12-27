use crate::core::auth::{Account, AccountKind};
use crate::core::dpapi;
use crate::theme::AppearanceMode;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HomeWidgetCfg {
    pub key: String,
    pub title: String,
    pub visible: bool,
    #[serde(default = "default_widget_span")]
    pub span: u8, // 1 = half-row, 2 = full-row
}

fn default_widget_span() -> u8 {
    1
}

impl HomeWidgetCfg {
    pub fn defaults() -> Vec<Self> {
        vec![
            Self { key: "pinned".into(), title: "置顶启动卡片".into(), visible: true, span: 2 },
            Self { key: "account".into(), title: "当前账号与运行环境".into(), visible: true, span: 1 },
            Self { key: "stats".into(), title: "游玩与系统统计".into(), visible: true, span: 1 },
            Self { key: "worlds".into(), title: "最近世界存档".into(), visible: true, span: 1 },
            Self { key: "news".into(), title: "Minecraft 新闻".into(), visible: true, span: 1 },
            Self { key: "java".into(), title: "运行环境 (Java)".into(), visible: false, span: 1 },
            Self { key: "shortcuts".into(), title: "快捷操作".into(), visible: false, span: 1 },
            Self { key: "greeting".into(), title: "每日挑战".into(), visible: false, span: 1 },
            Self { key: "server".into(), title: "服务器直连探测".into(), visible: false, span: 1 },
        ]
    }
}

/// Per-instance settings persisted to `<instance_dir>/tsuru_profile.json` (1:1 with WPF VersionSettingsPage).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct InstanceProfile {
    pub custom_icon_path: String,
    pub update_channel: String, // "release" | "beta" | "alpha"
    pub custom_window: bool,
    pub fullscreen: bool,
    pub maximize: bool,
    pub width: u32,
    pub height: u32,
    pub window_title: String,
    pub custom_java: bool,
    pub java_path: String,
    pub custom_memory: bool,
    pub max_ram_mb: u32,
    pub custom_jvm_args: bool,
    pub jvm_args: String,
    pub custom_env_vars: bool,
    pub env_vars: String,
    pub custom_hooks: bool,
    pub pre_launch_cmd: String,
    pub post_exit_cmd: String,
    pub hook_timeout_secs: u32,
    pub extra_game_args: String,
    pub ignore_java_warning: bool,
    pub skip_integrity_check: bool,
    pub disable_mod_update_check: bool,
}

impl Default for InstanceProfile {
    fn default() -> Self {
        Self {
            custom_icon_path: String::new(),
            update_channel: "release".into(),
            custom_window: false,
            fullscreen: false,
            maximize: false,
            width: 854,
            height: 480,
            window_title: String::new(),
            custom_java: false,
            java_path: String::new(),
            custom_memory: false,
            max_ram_mb: 4096,
            custom_jvm_args: false,
            jvm_args: String::new(),
            custom_env_vars: false,
            env_vars: String::new(),
            custom_hooks: false,
            pre_launch_cmd: String::new(),
            post_exit_cmd: String::new(),
            hook_timeout_secs: 60,
            extra_game_args: String::new(),
            ignore_java_warning: false,
            skip_integrity_check: false,
            disable_mod_update_check: false,
        }
    }
}

pub fn load_instance_profile(instance_dir: &Path) -> InstanceProfile {
    let p = instance_dir.join("tsuru_profile.json");
    std::fs::read_to_string(&p)
        .ok()
        .and_then(|s| serde_json::from_str::<InstanceProfile>(&s).ok())
        .unwrap_or_default()
}

pub fn save_instance_profile(instance_dir: &Path, prof: &InstanceProfile) {
    let _ = std::fs::create_dir_all(instance_dir);
    let p = instance_dir.join("tsuru_profile.json");
    if let Ok(json) = serde_json::to_string_pretty(prof) {
        let _ = std::fs::write(p, json);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LauncherConfig {
    pub theme_mode: String,
    pub accent_color: String,
    pub custom_accent_hex: String,
    pub follow_system_accent: bool,
    pub glass_transparency: f32,
    pub enable_specular_highlight: bool,
    pub background_image_path: String,
    pub background_opacity: f32,
    pub background_blur: f32,
    pub game_path: String,
    pub custom_game_dirs: Vec<String>,
    pub java_path: String,
    pub auto_memory: bool,
    pub max_ram_mb: u32,
    pub min_ram_mb: u32,
    pub version_isolation: bool,
    pub use_generational_zgc: bool,
    pub launcher_visibility: String, // "keep" | "hide" | "close"
    pub process_priority: String,    // "normal" | "high"
    pub window_fullscreen: bool,
    pub window_maximize: bool,
    pub window_width: u32,
    pub window_height: u32,
    pub window_title: String,
    pub extra_jvm_args: String,
    pub env_vars: String,
    pub extra_game_args: String,
    pub pre_launch_cmd: String,
    pub post_exit_cmd: String,
    pub hook_timeout_secs: u32,
    pub ignore_java_warning: bool,
    pub skip_integrity_check: bool,
    pub disable_mod_update_check: bool,
    pub update_channel: String,
    pub show_launch_log_on_start: bool,
    pub privacy_mode: bool,
    pub hidden_pages: Vec<String>,
    pub favorite_lab_tools: Vec<String>,
    pub prefer_mcim_mirror: bool,
    pub download_source: String, // "bmclapi" | "official"
    pub max_download_threads: u32,
    pub modrinth_api_url: String,
    pub curseforge_api_key: String,
    pub language: String, // "zh-CN" | "en-US"
    pub accounts: Vec<Account>,
    pub current_account_key: String,
    pub username: String,
    pub account_type_label: String,
    pub account_uuid: String,
    pub selected_version: String,
    pub server_address: String,
    pub favorite_servers: Vec<crate::core::server_ping::SavedServer>,
    pub home_minimal: bool,
    pub home_compact: bool,
    pub home_widgets: Vec<HomeWidgetCfg>,
    pub total_launches: u32,
    pub total_play_seconds: u64,
    pub last_launch_unix: i64,
    pub instance_last_played: HashMap<String, i64>,
    pub active_skin_name: String,
    pub skin_slim: bool,
}

impl Default for LauncherConfig {
    fn default() -> Self {
        let game_path = default_minecraft_dir().to_string_lossy().to_string();
        Self {
            theme_mode: "dark".into(),
            accent_color: "green".into(),
            custom_accent_hex: "#10B981".into(),
            follow_system_accent: false,
            glass_transparency: 0.50,
            enable_specular_highlight: true,
            background_image_path: String::new(),
            background_opacity: 0.40,
            background_blur: 0.0,
            game_path,
            custom_game_dirs: Vec::new(),
            java_path: String::new(),
            auto_memory: false,
            max_ram_mb: 4096,
            min_ram_mb: 512,
            version_isolation: true,
            use_generational_zgc: false,
            launcher_visibility: "keep".into(),
            process_priority: "normal".into(),
            window_fullscreen: false,
            window_maximize: false,
            window_width: 854,
            window_height: 480,
            window_title: String::new(),
            extra_jvm_args: String::new(),
            env_vars: String::new(),
            extra_game_args: String::new(),
            pre_launch_cmd: String::new(),
            post_exit_cmd: String::new(),
            hook_timeout_secs: 60,
            ignore_java_warning: false,
            skip_integrity_check: false,
            disable_mod_update_check: false,
            update_channel: "release".into(),
            show_launch_log_on_start: true,
            privacy_mode: false,
            hidden_pages: Vec::new(),
            favorite_lab_tools: Vec::new(),
            prefer_mcim_mirror: true,
            download_source: "bmclapi".into(),
            max_download_threads: 64,
            modrinth_api_url: String::new(),
            curseforge_api_key: String::new(),
            language: "zh-CN".into(),
            accounts: Vec::new(),
            current_account_key: String::new(),
            username: "Player".into(),
            account_type_label: "离线账户".into(),
            account_uuid: String::new(),
            selected_version: String::new(),
            server_address: String::new(),
            favorite_servers: Vec::new(),
            home_minimal: true,
            home_compact: false,
            home_widgets: HomeWidgetCfg::defaults(),
            total_launches: 0,
            total_play_seconds: 0,
            last_launch_unix: 0,
            instance_last_played: HashMap::new(),
            active_skin_name: String::new(),
            skin_slim: false,
        }
    }
}

pub fn default_minecraft_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".minecraft")
}

pub fn tsuru_appdata_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("TsuruLauncher")
}

pub fn tsuru_local_cache_dir() -> PathBuf {
    dirs::cache_dir()
        .or_else(dirs::data_local_dir)
        .unwrap_or_else(tsuru_appdata_dir)
        .join("TsuruLauncher")
        .join("cache")
}

pub fn rs_config_path() -> PathBuf {
    tsuru_appdata_dir().join("config-rs.json")
}

/// Loads `config-rs.json` (with DPAPI token decryption) and syncs accounts/theme/wallpaper/stats from WPF `config.json`
/// (decrypting WPF `"dpapi:<base64>"` tokens via Windows DPAPI so real Microsoft/Yggdrasil sessions work seamlessly!).
pub fn load_config() -> LauncherConfig {
    let rs_exists = rs_config_path().is_file();
    let mut cfg = std::fs::read_to_string(rs_config_path())
        .ok()
        .and_then(|raw| serde_json::from_str::<LauncherConfig>(&raw).ok())
        .unwrap_or_default();

    // Decrypt any DPAPI tokens stored in `config-rs.json`
    for acc in &mut cfg.accounts {
        acc.access_token = dpapi::unprotect_token(&acc.access_token);
        acc.refresh_token = dpapi::unprotect_token(&acc.refresh_token);
        acc.client_token = dpapi::unprotect_token(&acc.client_token);
    }

    if cfg.home_widgets.is_empty() {
        cfg.home_widgets = HomeWidgetCfg::defaults();
    } else {
        // Ensure newly added widget types exist in config
        for def in HomeWidgetCfg::defaults() {
            if !cfg.home_widgets.iter().any(|w| w.key == def.key) {
                cfg.home_widgets.push(def);
            }
        }
    }

    let wpf_path = tsuru_appdata_dir().join("config.json");
    if let Ok(raw) = std::fs::read_to_string(&wpf_path) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) {
            if !rs_exists {
                if let Some(s) = v.get("ThemeMode").and_then(|x| x.as_str()) {
                    if !s.trim().is_empty() {
                        cfg.theme_mode = s.to_ascii_lowercase();
                    }
                }
                if let Some(s) = v.get("AccentColor").and_then(|x| x.as_str()) {
                    if !s.trim().is_empty() {
                        cfg.accent_color = s.to_ascii_lowercase();
                    }
                }
                if let Some(g) = v.get("GlassTransparency").and_then(|x| x.as_f64()) {
                    cfg.glass_transparency = (g as f32).clamp(0.0, 1.0);
                }
                if let Some(b) = v.get("EnableSpecularHighlight").and_then(|x| x.as_bool()) {
                    cfg.enable_specular_highlight = b;
                }
                // WPF BackgroundOpacity is foreground scrim opacity (0.6 scrim => 0.40 wallpaper visibility)
                if let Some(op) = v.get("BackgroundOpacity").and_then(|x| x.as_f64()) {
                    cfg.background_opacity = (1.0 - op as f32).clamp(0.10, 0.90);
                }
                if let Some(bl) = v.get("BlurEffectRadius").and_then(|x| x.as_f64()) {
                    cfg.background_blur = (bl as f32).clamp(0.0, 50.0);
                }
                if let Some(b) = v.get("HomeMinimal").and_then(|x| x.as_bool()) {
                    cfg.home_minimal = b;
                }
                if let Some(b) = v.get("UseGenerationalZgc").and_then(|x| x.as_bool()) {
                    cfg.use_generational_zgc = b;
                }
                if cfg.background_image_path.is_empty() {
                    if let Some(s) = v.get("BackgroundImagePath").and_then(|x| x.as_str()) {
                        cfg.background_image_path = s.to_string();
                    }
                }
                if let Some(s) = v.get("JavaPath").and_then(|x| x.as_str()) {
                    if !s.trim().is_empty() && cfg.java_path.is_empty() {
                        cfg.java_path = s.to_string();
                    }
                }
                if let Some(m) = v.get("MaxRam").and_then(|x| x.as_u64()) {
                    if m >= 512 {
                        cfg.max_ram_mb = m as u32;
                    }
                }
                if let Some(s) = v.get("LastSelectedVersionId").and_then(|x| x.as_str()) {
                    if !s.trim().is_empty() && cfg.selected_version.is_empty() {
                        cfg.selected_version = s.to_string();
                    }
                }
                if let Some(s) = v.get("QuickConnectServerAddress").and_then(|x| x.as_str()) {
                    if cfg.server_address.is_empty() {
                        cfg.server_address = s.to_string();
                    }
                }
                if let Some(n) = v.get("LaunchCount").and_then(|x| x.as_u64()) {
                    cfg.total_launches = cfg.total_launches.max(n as u32);
                }
                if let Some(secs) = v.get("TotalPlaySeconds").and_then(|x| x.as_u64()) {
                    cfg.total_play_seconds = cfg.total_play_seconds.max(secs);
                }
                if let Some(key) = v.get("CurseForgeApiKey").and_then(|x| x.as_str()) {
                    if cfg.curseforge_api_key.is_empty() && !key.trim().is_empty() {
                        cfg.curseforge_api_key = key.to_string();
                    }
                }
            }

            if let Some(s) = v.get("GamePath").and_then(|x| x.as_str()) {
                if !s.trim().is_empty() && (!rs_exists || cfg.game_path.is_empty()) {
                    cfg.game_path = s.to_string();
                }
            }

            // Sync & DPAPI-decrypt accounts from WPF ONLY on first-ever migration (never resurrect deleted accounts!)
            if !rs_exists && cfg.accounts.is_empty() {
                if let Some(arr) = v.get("Accounts").and_then(|a| a.as_array()) {
                    for acc in arr {
                        let name = acc.get("Username").and_then(|x| x.as_str()).unwrap_or("").trim();
                        if name.is_empty() {
                            continue;
                        }
                        let uuid = acc.get("Uuid").and_then(|x| x.as_str()).unwrap_or("").to_string();
                        let kind = parse_wpf_account_kind(acc.get("Type"));
                        let ygg = acc.get("YggdrasilServer").and_then(|x| x.as_str()).unwrap_or("").to_string();
                        // Decrypt real DPAPI tokens! Prefer MinecraftAccessToken for Microsoft accounts!
                        let raw_mc = acc
                            .get("MinecraftAccessToken")
                            .or_else(|| acc.get("AccessToken"))
                            .and_then(|x| x.as_str())
                            .unwrap_or("");
                        let raw_ref = acc.get("RefreshToken").and_then(|x| x.as_str()).unwrap_or("");
                        let raw_cli = acc.get("ClientToken").and_then(|x| x.as_str()).unwrap_or("");

                        cfg.accounts.push(Account {
                            username: name.to_string(),
                            uuid: if uuid.is_empty() {
                                crate::core::minecraft::offline_uuid(name)
                            } else {
                                uuid
                            },
                            kind,
                            access_token: dpapi::unprotect_token(raw_mc),
                            refresh_token: dpapi::unprotect_token(raw_ref),
                            client_token: dpapi::unprotect_token(raw_cli),
                            yggdrasil_server: ygg,
                            expiry_unix: 0,
                        });
                    }
                }
                if let Some(cur_key) = v.get("CurrentAccountKey").and_then(|x| x.as_str()) {
                    if !cur_key.is_empty() {
                        cfg.current_account_key = cur_key.to_string();
                    }
                }
            }
        }
    }

    if !rs_exists && cfg.accounts.is_empty() {
        let name = if cfg.username.trim().is_empty() {
            "Player".to_string()
        } else {
            cfg.username.clone()
        };
        let acc = Account {
            username: name.clone(),
            uuid: if cfg.account_uuid.is_empty() {
                crate::core::minecraft::offline_uuid(&name)
            } else {
                cfg.account_uuid.clone()
            },
            kind: AccountKind::Offline,
            access_token: format!("{:032x}", chrono::Utc::now().timestamp_nanos_opt().unwrap_or(1)),
            refresh_token: String::new(),
            client_token: String::new(),
            yggdrasil_server: String::new(),
            expiry_unix: 0,
        };
        cfg.current_account_key = acc.key();
        cfg.accounts.push(acc);
    }

    cfg.sync_active_account_fields();
    cfg
}

fn parse_wpf_account_kind(v: Option<&serde_json::Value>) -> AccountKind {
    match v.and_then(|x| x.as_i64()) {
        Some(1) => AccountKind::Microsoft,
        Some(2) => AccountKind::Yggdrasil,
        _ => match v.and_then(|x| x.as_str()) {
            Some("Microsoft") => AccountKind::Microsoft,
            Some("Yggdrasil") => AccountKind::Yggdrasil,
            _ => AccountKind::Offline,
        },
    }
}

/// Atomic DPAPI-encrypted config save (`.tmp` + backup `.bak` + rename, matching WPF `ConfigService.cs`).
pub fn save_config(cfg: &LauncherConfig) {
    let path = rs_config_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut disk_cfg = cfg.clone();
    for acc in &mut disk_cfg.accounts {
        acc.access_token = dpapi::protect_token(&acc.access_token);
        acc.refresh_token = dpapi::protect_token(&acc.refresh_token);
        acc.client_token = dpapi::protect_token(&acc.client_token);
    }
    if let Ok(json) = serde_json::to_string_pretty(&disk_cfg) {
        let tmp = path.with_extension("json.tmp");
        let bak = path.with_extension("json.bak");
        if std::fs::write(&tmp, json).is_ok() {
            if path.is_file() {
                let _ = std::fs::copy(&path, &bak);
            }
            let _ = std::fs::rename(&tmp, &path).or_else(|_| {
                std::fs::copy(&tmp, &path).map(|_| ())
            });
            let _ = std::fs::remove_file(&tmp);
        }
    }
}

pub fn account_matches_key(a: &Account, raw_key: &str) -> bool {
    let stripped = raw_key
        .strip_prefix("ms:")
        .or_else(|| raw_key.strip_prefix("ygg:"))
        .or_else(|| raw_key.strip_prefix("off:"))
        .unwrap_or(raw_key);
    a.key().eq_ignore_ascii_case(raw_key)
        || a.key().eq_ignore_ascii_case(stripped)
        || (!a.uuid.is_empty() && a.uuid.eq_ignore_ascii_case(stripped))
}

impl LauncherConfig {
    pub fn appearance_mode(&self) -> AppearanceMode {
        AppearanceMode::from_str_loose(&self.theme_mode)
    }

    pub fn is_english(&self) -> bool {
        self.language.eq_ignore_ascii_case("en-US")
    }

    pub fn effective_accent(&self) -> String {
        if self.follow_system_accent {
            if let Some(hex) = crate::core::win_dialog::read_windows_accent_hex() {
                return hex;
            }
        }
        if self.accent_color == "custom" {
            self.custom_accent_hex.clone()
        } else {
            self.accent_color.clone()
        }
    }

    pub fn format_playtime(&self) -> String {
        if self.total_play_seconds >= 3600 {
            format!("{:.1} h", self.total_play_seconds as f64 / 3600.0)
        } else {
            format!("{} min", self.total_play_seconds / 60)
        }
    }

    pub fn active_account(&self) -> Account {
        self.accounts
            .iter()
            .find(|a| account_matches_key(a, &self.current_account_key))
            .or_else(|| self.accounts.first())
            .cloned()
            .unwrap_or_else(|| Account {
                username: self.username.clone(),
                uuid: if self.account_uuid.is_empty() {
                    crate::core::minecraft::offline_uuid(&self.username)
                } else {
                    self.account_uuid.clone()
                },
                kind: AccountKind::Offline,
                access_token: "0".into(),
                refresh_token: String::new(),
                client_token: String::new(),
                yggdrasil_server: String::new(),
                expiry_unix: 0,
            })
    }

    pub fn sync_active_account_fields(&mut self) {
        if self.accounts.is_empty() {
            self.current_account_key.clear();
            self.username = "未登录".into();
            self.account_uuid.clear();
            self.account_type_label = "未添加账号".into();
            return;
        }
        let acc = self.active_account();
        self.current_account_key = acc.key();
        self.username = acc.username;
        self.account_uuid = acc.uuid;
        self.account_type_label = acc.kind.long_label().into();
    }

    pub fn upsert_account(&mut self, acc: Account) {
        let key = acc.key();
        if let Some(existing) = self.accounts.iter_mut().find(|a| {
            a.key().eq_ignore_ascii_case(&key)
                || (a.username.eq_ignore_ascii_case(&acc.username)
                    && a.kind == acc.kind
                    && a.yggdrasil_server.eq_ignore_ascii_case(&acc.yggdrasil_server))
        }) {
            *existing = acc;
        } else {
            self.accounts.push(acc);
        }
        self.current_account_key = key;
        self.sync_active_account_fields();
    }

    /// Always includes Current folder, Official `.minecraft`, and all persisted Custom folders (never drops Official!).
    pub fn all_game_dirs(&self) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = Vec::new();
        let official = default_minecraft_dir().to_string_lossy().to_string();
        if !self.game_path.trim().is_empty() {
            let lbl = if self.game_path.eq_ignore_ascii_case(&official) {
                "官方启动器目录 (.minecraft)"
            } else {
                "当前文件夹"
            };
            out.push((lbl.into(), self.game_path.clone()));
        }
        if !out.iter().any(|(_, p)| p.eq_ignore_ascii_case(&official)) {
            out.push(("官方启动器目录 (.minecraft)".into(), official));
        }
        for d in &self.custom_game_dirs {
            if !d.trim().is_empty() && !out.iter().any(|(_, p)| p.eq_ignore_ascii_case(d)) {
                out.push(("自定义目录".into(), d.clone()));
            }
        }
        out
    }
}

/// Loads and optionally blurs/downscales the background wallpaper.
pub fn load_wallpaper_rgba(path: &str, blur_radius: f32) -> Option<(u32, u32, Vec<u8>)> {
    let p = if !path.trim().is_empty() {
        PathBuf::from(path)
    } else {
        return None;
    };
    if !p.is_file() {
        return None;
    }
    let img = image::open(&p).ok()?;
    let resized = img.thumbnail(1280, 800);
    let processed = if blur_radius > 0.5 {
        resized.blur((blur_radius * 0.40).min(18.0))
    } else {
        resized
    };
    let rgba = processed.to_rgba8();
    let (w, h) = rgba.dimensions();
    Some((w, h, rgba.into_raw()))
}
