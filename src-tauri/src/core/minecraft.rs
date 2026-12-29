use crate::core::auth::{self, Account, AccountKind};
use crate::core::config::tsuru_appdata_dir;
use md5::{Digest, Md5};
use serde_json::Value;
use std::collections::{HashSet, VecDeque};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

#[allow(dead_code)]
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct LocalInstance {
    pub id: String,
    pub mc_version: String,
    pub loader: String,
    pub loader_version: String,
    pub release_type: String,
    pub required_java: u32,
    pub version_dir: PathBuf,
    pub mod_count: usize,
    pub last_modified_unix: i64,
    pub is_broken: bool,
    pub has_modpack_meta: bool,
    pub has_servers_dat: bool,
}

impl LocalInstance {
    pub fn subtitle(&self) -> String {
        if self.is_broken {
            return "配置不完整（缺少或损坏版本 JSON）".into();
        }
        let kind = match self.release_type.as_str() {
            "release" => "正式版",
            "snapshot" => "快照版",
            "old_beta" => "Beta",
            "old_alpha" => "Alpha",
            _ => "版本",
        };
        if self.loader == "Vanilla" {
            format!("{} · 原版 · Java {}+", kind, self.required_java)
        } else if self.loader_version.is_empty() {
            format!("{} · {} · Java {}+", kind, self.loader, self.required_java)
        } else {
            format!(
                "{} · {} {} · Java {}+",
                kind, self.loader, self.loader_version, self.required_java
            )
        }
    }

    pub fn supports_mods(&self) -> bool {
        !self.is_broken && self.loader != "Vanilla"
    }
}

/// Scans `<minecraft_dir>/versions/*` including `Broken` directories (missing/invalid JSON) 1:1 with WPF `VersionDetectionService`.
pub fn scan_local_instances(minecraft_dir: &Path) -> Vec<LocalInstance> {
    let versions_dir = minecraft_dir.join("versions");
    let Ok(entries) = fs::read_dir(&versions_dir) else {
        return Vec::new();
    };

    let mut list = Vec::new();
    for entry in entries.flatten() {
        let dir = entry.path();
        if !dir.is_dir() {
            continue;
        }
        let Some(id) = dir.file_name().and_then(|s| s.to_str()).map(|s| s.to_string()) else {
            continue;
        };
        if id.starts_with('.') {
            continue;
        }
        let json_path = dir.join(format!("{}.json", id));
        let last_modified_unix = fs::metadata(&dir)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);

        let raw_opt = fs::read_to_string(&json_path).ok();
        let val_opt = raw_opt
            .as_deref()
            .and_then(|r| serde_json::from_str::<Value>(r).ok());

        let has_modpack_meta = dir.join("modrinth.index.json").is_file()
            || dir.join("manifest.json").is_file()
            || dir.join("instance.cfg").is_file();
        let has_servers_dat = dir.join("servers.dat").is_file() || dir.join("server.properties").is_file();

        let mods_dir = dir.join("mods");
        let mod_count = fs::read_dir(&mods_dir)
            .map(|rd| {
                rd.flatten()
                    .filter(|e| {
                        let name = e.file_name().to_string_lossy().to_ascii_lowercase();
                        name.ends_with(".jar") || name.ends_with(".jar.disabled") || name.ends_with(".zip")
                    })
                    .count()
            })
            .unwrap_or(0);

        let Some(val) = val_opt else {
            list.push(LocalInstance {
                id: id.clone(),
                mc_version: id,
                loader: "损坏".into(),
                loader_version: String::new(),
                release_type: "broken".into(),
                required_java: 21,
                version_dir: dir,
                mod_count,
                last_modified_unix,
                is_broken: true,
                has_modpack_meta,
                has_servers_dat,
            });
            continue;
        };

        let inherits = val.get("inheritsFrom").and_then(|v| v.as_str()).unwrap_or("");
        let tsuru_mc = val.get("tsuru_mc_version").and_then(|v| v.as_str()).unwrap_or("");
        let mc_version = if !inherits.is_empty() {
            inherits.to_string()
        } else if !tsuru_mc.is_empty() {
            tsuru_mc.to_string()
        } else {
            id.clone()
        };

        let parent_val = if !inherits.is_empty() {
            let parent_json = versions_dir.join(inherits).join(format!("{}.json", inherits));
            fs::read_to_string(parent_json)
                .ok()
                .and_then(|pr| serde_json::from_str::<Value>(&pr).ok())
        } else {
            None
        };

        let has_main_class = val
            .get("mainClass")
            .and_then(|v| v.as_str())
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false)
            || parent_val
                .as_ref()
                .and_then(|p| p.get("mainClass"))
                .and_then(|v| v.as_str())
                .map(|s| !s.trim().is_empty())
                .unwrap_or(false);
        let parent_missing = !inherits.is_empty() && parent_val.is_none();

        if !has_main_class || parent_missing {
            list.push(LocalInstance {
                id,
                mc_version,
                loader: "损坏".into(),
                loader_version: String::new(),
                release_type: "broken".into(),
                required_java: 21,
                version_dir: dir,
                mod_count,
                last_modified_unix,
                is_broken: true,
                has_modpack_meta,
                has_servers_dat,
            });
            continue;
        }

        let (loader, loader_version) = detect_loader(&id, &val);
        let release_type = val
            .get("type")
            .and_then(|v| v.as_str())
            .unwrap_or("release")
            .to_string();

        let mut required_java = val
            .get("javaVersion")
            .and_then(|j| j.get("majorVersion"))
            .and_then(|m| m.as_u64())
            .unwrap_or(0) as u32;

        if required_java == 0 {
            if let Some(ref pv) = parent_val {
                required_java = pv
                    .get("javaVersion")
                    .and_then(|j| j.get("majorVersion"))
                    .and_then(|m| m.as_u64())
                    .unwrap_or(0) as u32;
            }
        }
        if required_java == 0 {
            required_java = infer_java_from_mc(&mc_version);
        }

        list.push(LocalInstance {
            id,
            mc_version,
            loader,
            loader_version,
            release_type,
            required_java,
            version_dir: dir,
            mod_count,
            last_modified_unix,
            is_broken: false,
            has_modpack_meta,
            has_servers_dat,
        });
    }

    list.sort_by(|a, b| {
        a.is_broken
            .cmp(&b.is_broken)
            .then_with(|| b.last_modified_unix.cmp(&a.last_modified_unix))
            .then_with(|| a.id.cmp(&b.id))
    });
    list
}

fn detect_loader(id: &str, json: &Value) -> (String, String) {
    let main_class = json.get("mainClass").and_then(|v| v.as_str()).unwrap_or("");
    let lower = id.to_ascii_lowercase();
    let lib_names: Vec<&str> = json
        .get("libraries")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|l| l.get("name").and_then(|n| n.as_str()))
                .collect()
        })
        .unwrap_or_default();

    let find_lib_ver = |prefix: &str| -> Option<String> {
        lib_names.iter().find_map(|n| {
            let rest = n.strip_prefix(prefix)?;
            let ver = rest.split(':').next()?.trim();
            if ver.is_empty() { None } else { Some(ver.to_string()) }
        })
    };

    if main_class.contains("quilt")
        || lower.contains("quilt")
        || lib_names.iter().any(|n| n.starts_with("org.quiltmc:quilt-loader:"))
    {
        let ver = find_lib_ver("org.quiltmc:quilt-loader:")
            .or_else(|| extract_after(&lower, "quilt-loader-"))
            .or_else(|| extract_after(&lower, "quilt-"))
            .unwrap_or_default();
        return ("Quilt".into(), ver);
    }
    if main_class.contains("fabric")
        || lower.contains("fabric")
        || lib_names.iter().any(|n| n.starts_with("net.fabricmc:fabric-loader:"))
    {
        let ver = find_lib_ver("net.fabricmc:fabric-loader:")
            .or_else(|| extract_after(&lower, "fabric-loader-"))
            .or_else(|| extract_after(&lower, "fabric-"))
            .unwrap_or_default();
        return ("Fabric".into(), ver);
    }
    if lower.contains("neoforge")
        || main_class.contains("neoforge")
        || lib_names.iter().any(|n| n.starts_with("net.neoforged:"))
    {
        let ver = find_lib_ver("net.neoforged:neoforge:")
            .or_else(|| extract_after(&lower, "neoforge-"))
            .unwrap_or_default();
        return ("NeoForge".into(), ver);
    }
    if lower.contains("forge")
        || main_class.contains("cpw.mods")
        || main_class.contains("minecraftforge")
        || lib_names.iter().any(|n| n.starts_with("net.minecraftforge:forge:"))
    {
        let ver = find_lib_ver("net.minecraftforge:forge:")
            .map(|v| v.split('-').nth(1).unwrap_or(&v).to_string())
            .or_else(|| extract_after(&lower, "forge-"))
            .unwrap_or_default();
        return ("Forge".into(), ver);
    }
    if lower.contains("optifine") || lib_names.iter().any(|n| n.starts_with("optifine:")) {
        let ver = find_lib_ver("optifine:OptiFine:").unwrap_or_default();
        return ("OptiFine".into(), ver);
    }
    ("Vanilla".into(), String::new())
}

fn extract_after(haystack: &str, needle: &str) -> Option<String> {
    let idx = haystack.find(needle)?;
    let rest = &haystack[idx + needle.len()..];
    let token: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '_' || *c == '+')
        .collect();
    if token.is_empty() { None } else { Some(token) }
}

pub fn infer_java_from_mc(mc: &str) -> u32 {
    let nums: Vec<u32> = mc
        .split('.')
        .filter_map(|p| p.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().ok())
        .collect();
    if nums.is_empty() { return 21; }
    if nums[0] >= 26 { return 25; }
    if nums[0] == 1 && nums.len() >= 2 {
        match nums[1] {
            0..=16 => 8,
            17 => 16,
            18..=20 => 17,
            _ => 21,
        }
    } else {
        21
    }
}

pub fn offline_uuid(username: &str) -> String {
    let mut hasher = Md5::new();
    hasher.update(format!("OfflinePlayer:{}", username).as_bytes());
    let mut bytes: [u8; 16] = hasher.finalize().into();
    bytes[6] = (bytes[6] & 0x0f) | 0x30;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    format!(
        "{}-{}-{}-{}-{}",
        hex::encode(&bytes[0..4]),
        hex::encode(&bytes[4..6]),
        hex::encode(&bytes[6..8]),
        hex::encode(&bytes[8..10]),
        hex::encode(&bytes[10..16])
    )
}

#[derive(Debug, Clone)]
pub struct LaunchRequest {
    pub minecraft_dir: PathBuf,
    pub version_id: String,
    pub java_path: PathBuf,
    pub java_major: u32,
    pub account: Account,
    pub min_ram_mb: u32,
    pub max_ram_mb: u32,
    pub version_isolation: bool,
    pub use_generational_zgc: bool,
    pub window_fullscreen: bool,
    pub window_maximize: bool,
    pub window_width: u32,
    pub window_height: u32,
    pub window_title: String,
    pub quick_play_server: Option<String>,
    pub quick_play_world: Option<String>,
    pub extra_jvm_args: String,
    pub extra_game_args: String,
    pub env_vars: String,
    pub pre_launch_cmd: String,
    pub post_exit_cmd: String,
    pub hook_timeout_secs: u32,
}

#[derive(Debug, Clone)]
pub struct LaunchOutcome {
    pub pid: u32,
    pub command_preview: String,
    pub initial_logs: Vec<String>,
    pub log_buffer: Arc<Mutex<LiveProcessBuffer>>,
    pub refreshed_account: Option<Account>,
}

#[derive(Debug)]
pub struct LiveProcessBuffer {
    pub lines: VecDeque<String>,
    pub total_lines: usize,
    pub exited: bool,
    pub exit_code: Option<i32>,
    pub elapsed_secs: u64,
}

impl Default for LiveProcessBuffer {
    fn default() -> Self {
        Self {
            lines: VecDeque::with_capacity(256),
            total_lines: 0,
            exited: false,
            exit_code: None,
            elapsed_secs: 0,
        }
    }
}

impl LiveProcessBuffer {
    pub fn push_line(&mut self, line: String) {
        if self.lines.len() >= 3000 {
            self.lines.pop_front();
        }
        self.lines.push_back(line);
        self.total_lines += 1;
    }

    pub fn lines_since(&self, since_total: usize) -> (Vec<String>, usize) {
        let new_count = self.total_lines.saturating_sub(since_total).min(self.lines.len());
        if new_count == 0 {
            return (Vec::new(), self.total_lines);
        }
        let start = self.lines.len() - new_count;
        let out = self.lines.iter().skip(start).cloned().collect();
        (out, self.total_lines)
    }
}

fn split_shell_args(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    for ch in raw.chars() {
        match quote {
            Some(q) if ch == q => quote = None,
            Some(_) => cur.push(ch),
            None if ch == '"' || ch == '\'' => quote = Some(ch),
            None if ch.is_whitespace() => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            None => cur.push(ch),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn is_legacy_quickplay_mc(mc: &str) -> bool {
    let nums: Vec<u32> = mc
        .split('.')
        .filter_map(|p| p.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().ok())
        .collect();
    nums.len() >= 2 && nums[0] == 1 && nums[1] < 20
}

fn split_host_port(addr: &str) -> (String, String) {
    let trimmed = addr.trim();
    if let Some(rest) = trimmed.strip_prefix('[') {
        if let Some(end) = rest.find(']') {
            let host = rest[..end].to_string();
            let port = rest[end + 1..]
                .strip_prefix(':')
                .filter(|p| !p.is_empty())
                .unwrap_or("25565")
                .to_string();
            return (host, port);
        }
    }
    if trimmed.matches(':').count() == 1 {
        if let Some((h, p)) = trimmed.rsplit_once(':') {
            if !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) {
                return (h.to_string(), p.to_string());
            }
        }
    }
    (trimmed.to_string(), "25565".to_string())
}

/// Complete launch pipeline: Pre-launch hook w/ timeout -> MS/Yggdrasil validate & refresh (persisted!) ->
/// authlib-injector + 4 API host props -> window title / maximize / env vars / extra game args ->
/// 3000-line timestamped live log streaming + disk log file + playtime accounting!
pub async fn launch_instance(req: LaunchRequest) -> Result<LaunchOutcome, String> {
    if !req.java_path.is_file() {
        return Err(format!("找不到 Java 可执行文件: {}", req.java_path.display()));
    }

    // 1. Pre-launch command with strict timeout (30..600s)
    if !req.pre_launch_cmd.trim().is_empty() {
        let secs = req.hook_timeout_secs.clamp(10, 600) as u64;
        let mut hcmd = Command::new("cmd");
        hcmd.args(["/C", req.pre_launch_cmd.trim()]);
        #[cfg(windows)]
        hcmd.creation_flags(0x0800_0000);
        let _ = tokio::time::timeout(std::time::Duration::from_secs(secs), hcmd.status()).await;
    }

    // 2. Microsoft 600s early refresh & Yggdrasil validate/refresh (DO NOT swallow auth failure!)
    let mut account = req.account.clone();
    let mut refreshed_account: Option<Account> = None;
    let mut extra_auth_args: Vec<String> = Vec::new();

    if account.kind == AccountKind::Microsoft {
        let now = chrono::Utc::now().timestamp();
        let needs_refresh = account.access_token.is_empty()
            || account.expiry_unix == 0
            || now > account.expiry_unix - 600;
        if needs_refresh {
            if !account.refresh_token.is_empty() {
                let refreshed = auth::refresh_microsoft_account(&account)
                    .await
                    .map_err(|e| format!("微软正版令牌续期失败（请重新登录）：{}", e))?;
                account = refreshed.clone();
                refreshed_account = Some(refreshed);
            } else if account.access_token.is_empty() {
                return Err("正版账号令牌缺失，请先在账号栏重新登录 Microsoft 账户".into());
            }
        }
    } else if account.kind == AccountKind::Yggdrasil && !account.yggdrasil_server.is_empty() {
        if let Some(updated) = auth::ensure_yggdrasil_valid(&account).await? {
            account = updated.clone();
            refreshed_account = Some(updated);
        }
        let jar = auth::ensure_authlib_injector().await?;
        let srv = account.yggdrasil_server.trim_end_matches('/');
        extra_auth_args.push(format!("-javaagent:{}={}", jar.display(), srv));
        extra_auth_args.push(format!("-Dminecraft.api.auth.host={}/authserver", srv));
        extra_auth_args.push(format!("-Dminecraft.api.account.host={}/api", srv));
        extra_auth_args.push(format!("-Dminecraft.api.session.host={}/sessionserver", srv));
        extra_auth_args.push(format!("-Dminecraft.api.services.host={}/minecraftservices", srv));
    }

    let versions_dir = req.minecraft_dir.join("versions");
    let child_dir = versions_dir.join(&req.version_id);
    let child_json_path = child_dir.join(format!("{}.json", req.version_id));
    let child_raw = fs::read_to_string(&child_json_path)
        .map_err(|e| format!("无法读取版本清单 {}: {}", child_json_path.display(), e))?;
    let child_json: Value = serde_json::from_str(&child_raw)
        .map_err(|e| format!("版本清单 JSON 解析失败: {}", e))?;

    let parent_json = if let Some(parent_id) = child_json.get("inheritsFrom").and_then(|v| v.as_str()) {
        let p = versions_dir.join(parent_id).join(format!("{}.json", parent_id));
        fs::read_to_string(&p)
            .ok()
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
    } else {
        None
    };

    let main_class = child_json
        .get("mainClass")
        .and_then(|v| v.as_str())
        .or_else(|| parent_json.as_ref().and_then(|p| p.get("mainClass")).and_then(|v| v.as_str()))
        .ok_or_else(|| "版本 JSON 缺少 mainClass".to_string())?
        .to_string();

    let asset_index = child_json
        .get("assets")
        .and_then(|v| v.as_str())
        .or_else(|| parent_json.as_ref().and_then(|p| p.get("assets")).and_then(|v| v.as_str()))
        .unwrap_or("legacy")
        .to_string();

    let game_dir = if req.version_isolation { child_dir.clone() } else { req.minecraft_dir.clone() };
    let _ = fs::create_dir_all(&game_dir);

    let natives_dir = child_dir.join("natives-rs");
    let _ = fs::create_dir_all(&natives_dir);
    for sub in ["java", "jna", "lwjgl", "netty"] {
        let _ = fs::create_dir_all(natives_dir.join(sub));
    }

    let libraries_dir = req.minecraft_dir.join("libraries");
    let mut cp_entries: Vec<PathBuf> = Vec::new();
    let mut seen_cp: HashSet<String> = HashSet::new();
    let mut seen_coords: HashSet<String> = HashSet::new();

    for source in [Some(&child_json), parent_json.as_ref()].into_iter().flatten() {
        if let Some(libs) = source.get("libraries").and_then(|v| v.as_array()) {
            for lib in libs {
                if !rules_allow_windows(lib) { continue; }
                let coord_key = lib
                    .get("name")
                    .and_then(|n| n.as_str())
                    .and_then(maven_coord_key);
                if let Some(ref ck) = coord_key {
                    if !seen_coords.insert(ck.clone()) {
                        continue;
                    }
                }
                if let Some(path) = resolve_library_path(&libraries_dir, lib) {
                    if path.is_file() {
                        let key = path.to_string_lossy().to_ascii_lowercase();
                        if seen_cp.insert(key) {
                            cp_entries.push(path);
                        }
                    }
                }
                if let Some(native_path) = resolve_windows_native_path(&libraries_dir, lib) {
                    if native_path.is_file() {
                        let _ = extract_native_jar(&native_path, &natives_dir);
                    }
                }
            }
        }
    }

    let child_jar = child_dir.join(format!("{}.jar", req.version_id));
    if child_jar.is_file() {
        cp_entries.push(child_jar);
    } else if let Some(parent_id) = child_json.get("inheritsFrom").and_then(|v| v.as_str()) {
        let parent_jar = versions_dir.join(parent_id).join(format!("{}.jar", parent_id));
        if parent_jar.is_file() {
            cp_entries.push(parent_jar);
        }
    }

    let cp_joined = cp_entries
        .iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect::<Vec<_>>()
        .join(";");

    let uuid = if account.uuid.is_empty() { offline_uuid(&account.username) } else { account.uuid.clone() };
    let access_token = if account.access_token.is_empty() { "0".to_string() } else { account.access_token.clone() };
    let user_type = match account.kind {
        AccountKind::Microsoft => "msa",
        AccountKind::Yggdrasil => "mojang",
        AccountKind::Offline => "legacy",
    };

    let assets_dir = req.minecraft_dir.join("assets");

    let max_ram = req.max_ram_mb.max(512);
    let mut args: Vec<String> = Vec::new();
    if req.min_ram_mb >= 256 && req.min_ram_mb <= max_ram {
        args.push(format!("-Xms{}M", req.min_ram_mb));
    }
    args.push(format!("-Xmx{}M", max_ram));
    let can_use_zgc = req.use_generational_zgc && (req.java_major == 0 || req.java_major >= 15);
    if can_use_zgc {
        args.push("-XX:+UseZGC".into());
        if (21..=23).contains(&req.java_major) {
            args.push("-XX:+ZGenerational".into());
        }
    } else {
        args.extend([
            "-XX:+UnlockExperimentalVMOptions".into(),
            "-XX:+UseG1GC".into(),
            "-XX:G1NewSizePercent=20".into(),
            "-XX:G1ReservePercent=20".into(),
            "-XX:MaxGCPauseMillis=50".into(),
            "-XX:G1HeapRegionSize=32M".into(),
        ]);
    }
    args.extend(extra_auth_args);
    args.push(format!("-Djava.library.path={}", natives_dir.display()));
    args.push("-Dminecraft.launcher.brand=TsuruLauncherRS".into());
    args.push("-Dminecraft.launcher.version=2.0.1".into());

    for tok in split_shell_args(&req.extra_jvm_args) {
        args.push(tok);
    }

    for source in [parent_json.as_ref(), Some(&child_json)].into_iter().flatten() {
        if let Some(jvm_arr) = source.get("arguments").and_then(|a| a.get("jvm")).and_then(|v| v.as_array()) {
            for entry in jvm_arr {
                for raw_arg in extract_allowed_arg_strings(entry) {
                    if raw_arg == "-cp" || raw_arg == "${classpath}" || raw_arg.starts_with("-Djava.library.path=") {
                        continue;
                    }
                    let expanded = expand_vars(
                        &raw_arg, &account.username, &req.version_id, &uuid, &access_token, user_type,
                        &game_dir, &assets_dir, &asset_index, &natives_dir, &libraries_dir, &cp_joined,
                    );
                    args.push(expanded);
                }
            }
        }
    }

    args.push("-cp".into());
    args.push(cp_joined.clone());
    args.push(main_class);

    let mut game_args: Vec<String> = Vec::new();
    let has_modern_game_args = [parent_json.as_ref(), Some(&child_json)]
        .into_iter()
        .flatten()
        .any(|src| src.get("arguments").and_then(|a| a.get("game")).and_then(|v| v.as_array()).is_some());

    if has_modern_game_args {
        for source in [parent_json.as_ref(), Some(&child_json)].into_iter().flatten() {
            if let Some(ga) = source.get("arguments").and_then(|a| a.get("game")).and_then(|v| v.as_array()) {
                for entry in ga {
                    for raw_arg in extract_allowed_arg_strings(entry) {
                        game_args.push(expand_vars(
                            &raw_arg, &account.username, &req.version_id, &uuid, &access_token, user_type,
                            &game_dir, &assets_dir, &asset_index, &natives_dir, &libraries_dir, &cp_joined,
                        ));
                    }
                }
            }
        }
    } else if let Some(legacy) = child_json
        .get("minecraftArguments")
        .and_then(|v| v.as_str())
        .or_else(|| parent_json.as_ref().and_then(|p| p.get("minecraftArguments")).and_then(|v| v.as_str()))
    {
        for tok in legacy.split_whitespace() {
            game_args.push(expand_vars(
                tok, &account.username, &req.version_id, &uuid, &access_token, user_type,
                &game_dir, &assets_dir, &asset_index, &natives_dir, &libraries_dir, &cp_joined,
            ));
        }
    }

    if req.window_fullscreen {
        game_args.push("--fullscreen".into());
    } else if req.window_width >= 320 && req.window_height >= 240 {
        game_args.push("--width".into());
        game_args.push(req.window_width.clamp(320, 7680).to_string());
        game_args.push("--height".into());
        game_args.push(req.window_height.clamp(240, 4320).to_string());
    }
    let resolved_mc_ver = child_json
        .get("inheritsFrom")
        .and_then(|v| v.as_str())
        .or_else(|| child_json.get("tsuru_mc_version").and_then(|v| v.as_str()))
        .unwrap_or(&req.version_id);
    if let Some(ref srv) = req.quick_play_server {
        let trimmed = srv.trim();
        if !trimmed.is_empty() {
            if is_legacy_quickplay_mc(resolved_mc_ver) {
                let (host, port) = split_host_port(trimmed);
                game_args.push("--server".into());
                game_args.push(host);
                game_args.push("--port".into());
                game_args.push(port);
            } else {
                game_args.push("--quickPlayMultiplayer".into());
                game_args.push(trimmed.to_string());
            }
        }
    } else if let Some(ref world_name) = req.quick_play_world {
        let trimmed = world_name.trim();
        if !trimmed.is_empty() && !is_legacy_quickplay_mc(resolved_mc_ver) {
            game_args.push("--quickPlaySingleplayer".into());
            game_args.push(trimmed.to_string());
        }
    }
    for tok in split_shell_args(&req.extra_game_args) {
        game_args.push(tok);
    }
    args.extend(game_args);

    let mut preview_parts = Vec::with_capacity(args.len());
    let mut mask_next = false;
    for a in &args {
        if mask_next {
            preview_parts.push("***".to_string());
            mask_next = false;
        } else {
            if a == "--accessToken" { mask_next = true; }
            preview_parts.push(a.clone());
        }
    }
    let command_preview = format!("{} {}", req.java_path.display(), preview_parts.join(" "));

    let mut cmd = Command::new(&req.java_path);
    cmd.args(&args)
        .current_dir(&game_dir)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());

    // Inject custom KEY=VALUE;KEY2=VALUE2 environment variables
    for pair in req.env_vars.split(';') {
        if let Some((k, v)) = pair.split_once('=') {
            let kt = k.trim();
            if !kt.is_empty() {
                cmd.env(kt, v.trim());
            }
        }
    }

    let mut child = cmd.spawn().map_err(|e| format!("启动 Java 进程失败: {}", e))?;
    let pid = child.id().unwrap_or(0);
    let started_at = Instant::now();

    // If maximize or custom title requested, apply asynchronously via Win32 ShowWindow / SetWindowTextW
    let custom_title = req.window_title.trim().to_string();
    let want_max = req.window_maximize && !req.window_fullscreen;
    if (want_max || !custom_title.is_empty()) && pid > 0 {
        tokio::spawn(async move {
            let safe_title = custom_title.replace('\'', "''");
            for _ in 0..25 {
                tokio::time::sleep(std::time::Duration::from_millis(600)).await;
                let max_snippet = if want_max {
                    "[T.W]::ShowWindow($p.MainWindowHandle, 3) | Out-Null;"
                } else {
                    ""
                };
                let title_snippet = if !safe_title.is_empty() {
                    format!("[T.W]::SetWindowTextW($p.MainWindowHandle, '{}') | Out-Null;", safe_title)
                } else {
                    String::new()
                };
                let script = format!(
                    "$p = Get-Process -Id {} -ErrorAction SilentlyContinue; \
                     if ($p -and $p.MainWindowHandle -ne 0) {{ \
                       Add-Type -Name W -Namespace T -MemberDefinition '[DllImport(\"user32.dll\")] public static extern bool ShowWindow(IntPtr h, int n); [DllImport(\"user32.dll\", CharSet=CharSet.Unicode)] public static extern bool SetWindowTextW(IntPtr h, string s);'; \
                       {} {} Write-Output 'OK' }}",
                    pid, max_snippet, title_snippet
                );
                let mut c = Command::new("powershell");
                c.args(["-NoProfile", "-Command", &script]);
                #[cfg(windows)]
                c.creation_flags(0x0800_0000);
                if let Ok(o) = c.output().await {
                    if String::from_utf8_lossy(&o.stdout).contains("OK") {
                        break;
                    }
                }
            }
        });
    }

    let now_hms = chrono::Local::now().format("%H:%M:%S").to_string();
    let gc_label = if can_use_zgc {
        if (21..=23).contains(&req.java_major) { "Generational ZGC" } else { "ZGC" }
    } else {
        "G1GC"
    };
    let initial_logs = vec![
        format!("[{}] [STATUS] 已启动实例 {} (PID {})", now_hms, req.version_id, pid),
        format!("[{}] [STATUS] 账号: {} ({})", now_hms, account.username, account.kind.long_label()),
        format!("[{}] [STATUS] 工作目录: {}", now_hms, game_dir.display()),
        format!("[{}] [STATUS] 类路径: {} 个 JAR · GC: {}", now_hms, cp_entries.len(), gc_label),
    ];

    let log_dir = tsuru_appdata_dir().join("logs");
    let _ = fs::create_dir_all(&log_dir);
    let log_file_path = log_dir.join("latest_launch_rs.log");
    let _ = fs::write(&log_file_path, format!("{}\n[CMD] {}\n", initial_logs.join("\n"), command_preview));
    let log_writer: Arc<Mutex<Option<std::io::BufWriter<fs::File>>>> = Arc::new(Mutex::new(
        fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_file_path)
            .ok()
            .map(std::io::BufWriter::new),
    ));

    let log_buffer = Arc::new(Mutex::new(LiveProcessBuffer::default()));

    let stdout_task = child.stdout.take().map(|stdout| {
        let buf = Arc::clone(&log_buffer);
        let lw = Arc::clone(&log_writer);
        tokio::spawn(async move {
            let mut reader = BufReader::new(stdout);
            let mut raw = Vec::with_capacity(512);
            while let Ok(n) = reader.read_until(b'\n', &mut raw).await {
                if n == 0 {
                    break;
                }
                while matches!(raw.last(), Some(b'\n' | b'\r')) {
                    raw.pop();
                }
                let line = String::from_utf8_lossy(&raw).into_owned();
                raw.clear();
                let stamped = format!("[{}] {}", chrono::Local::now().format("%H:%M:%S"), line);
                if let Ok(mut wg) = lw.lock() {
                    if let Some(w) = wg.as_mut() {
                        let _ = writeln!(w, "{}", stamped);
                        let _ = w.flush();
                    }
                }
                if let Ok(mut guard) = buf.lock() {
                    guard.push_line(stamped);
                }
            }
        })
    });
    let stderr_task = child.stderr.take().map(|stderr| {
        let buf = Arc::clone(&log_buffer);
        let lw = Arc::clone(&log_writer);
        tokio::spawn(async move {
            let mut reader = BufReader::new(stderr);
            let mut raw = Vec::with_capacity(512);
            while let Ok(n) = reader.read_until(b'\n', &mut raw).await {
                if n == 0 {
                    break;
                }
                while matches!(raw.last(), Some(b'\n' | b'\r')) {
                    raw.pop();
                }
                let line = String::from_utf8_lossy(&raw).into_owned();
                raw.clear();
                let stamped = format!("[{}] [ERROR] {}", chrono::Local::now().format("%H:%M:%S"), line);
                if let Ok(mut wg) = lw.lock() {
                    if let Some(w) = wg.as_mut() {
                        let _ = writeln!(w, "{}", stamped);
                        let _ = w.flush();
                    }
                }
                if let Ok(mut guard) = buf.lock() {
                    guard.push_line(stamped);
                }
            }
        })
    });

    let post_cmd = req.post_exit_cmd.clone();
    let buf_exit = Arc::clone(&log_buffer);
    tokio::spawn(async move {
        let code = child.wait().await.ok().and_then(|s| s.code());
        if let Some(t) = stdout_task {
            let _ = t.await;
        }
        if let Some(t) = stderr_task {
            let _ = t.await;
        }
        let elapsed = started_at.elapsed().as_secs();
        if let Ok(mut guard) = buf_exit.lock() {
            guard.push_line(format!(
                "[{}] [EXIT] 游戏进程已退出 (退出码 {:?}, 游玩 {} 秒)",
                chrono::Local::now().format("%H:%M:%S"),
                code,
                elapsed
            ));
            guard.exited = true;
            guard.exit_code = code;
            guard.elapsed_secs = elapsed;
        }
        if !post_cmd.trim().is_empty() {
            let mut pc = Command::new("cmd");
            pc.args(["/C", post_cmd.trim()]);
            #[cfg(windows)]
            pc.creation_flags(0x0800_0000);
            let _ = pc.status().await;
        }
    });

    Ok(LaunchOutcome {
        pid,
        command_preview,
        initial_logs,
        log_buffer,
        refreshed_account,
    })
}

fn rules_allow_windows(node: &Value) -> bool {
    let Some(rules) = node.get("rules").and_then(|r| r.as_array()) else { return true; };
    let mut allowed = false;
    for rule in rules {
        let action = rule.get("action").and_then(|v| v.as_str()).unwrap_or("allow");
        if rule.get("features").is_some() { continue; }
        let os_obj = rule.get("os");
        let name_match = match os_obj.and_then(|o| o.get("name")).and_then(|n| n.as_str()) {
            None => true,
            Some(name) => name.eq_ignore_ascii_case("windows"),
        };
        let arch_match = match os_obj.and_then(|o| o.get("arch")).and_then(|a| a.as_str()) {
            None => true,
            Some(arch) => matches!(arch.to_ascii_lowercase().as_str(), "x64" | "amd64" | "x86_64"),
        };
        if name_match && arch_match { allowed = action == "allow"; }
    }
    allowed
}

fn extract_allowed_arg_strings(entry: &Value) -> Vec<String> {
    if let Some(s) = entry.as_str() { return vec![s.to_string()]; }
    if !rules_allow_windows(entry) { return Vec::new(); }
    match entry.get("value") {
        Some(Value::String(s)) => vec![s.clone()],
        Some(Value::Array(arr)) => arr.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect(),
        _ => Vec::new(),
    }
}

fn maven_coord_key(name: &str) -> Option<String> {
    let parts: Vec<&str> = name.split(':').collect();
    if parts.len() < 3 {
        return None;
    }
    let group = parts[0].trim().to_ascii_lowercase();
    let artifact = parts[1].trim().to_ascii_lowercase();
    let classifier = parts
        .get(3)
        .map(|c| c.split('@').next().unwrap_or(c).trim().to_ascii_lowercase())
        .unwrap_or_default();
    if classifier.is_empty() {
        Some(format!("{}:{}", group, artifact))
    } else {
        Some(format!("{}:{}:{}", group, artifact, classifier))
    }
}

fn resolve_library_path(libraries_dir: &Path, lib: &Value) -> Option<PathBuf> {
    if let Some(rel) = lib.get("downloads").and_then(|d| d.get("artifact")).and_then(|a| a.get("path")).and_then(|p| p.as_str()) {
        return Some(libraries_dir.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR)));
    }
    let name = lib.get("name").and_then(|n| n.as_str())?;
    let parts: Vec<&str> = name.split(':').collect();
    if parts.len() < 3 { return None; }
    let group_path = parts[0].replace('.', std::path::MAIN_SEPARATOR_STR);
    let artifact = parts[1];
    let version = parts[2];
    let file = if parts.len() >= 4 {
        format!("{}-{}-{}.jar", artifact, version, parts[3])
    } else {
        format!("{}-{}.jar", artifact, version)
    };
    Some(libraries_dir.join(group_path).join(artifact).join(version).join(file))
}

fn resolve_windows_native_path(libraries_dir: &Path, lib: &Value) -> Option<PathBuf> {
    let classifier = lib.get("natives")?.get("windows")?.as_str()?;
    let resolved = classifier.replace("${arch}", "64");
    let rel = lib.get("downloads")?.get("classifiers")?.get(&resolved)?.get("path")?.as_str()?;
    Some(libraries_dir.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR)))
}

fn extract_native_jar(jar_path: &Path, natives_dir: &Path) -> Result<(), String> {
    let file = fs::File::open(jar_path).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let name = entry.name().to_string();
        if entry.is_dir() || name.starts_with("META-INF") { continue; }
        if name.ends_with(".dll") || name.ends_with(".so") || name.ends_with(".dylib") {
            let file_name = Path::new(&name).file_name().unwrap_or_default();
            let out_path = natives_dir.join(file_name);
            if !out_path.exists() {
                if let Ok(mut out) = fs::File::create(&out_path) {
                    let _ = std::io::copy(&mut entry, &mut out);
                }
            }
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn expand_vars(
    s: &str,
    username: &str,
    version_id: &str,
    uuid: &str,
    access_token: &str,
    user_type: &str,
    game_dir: &Path,
    assets_dir: &Path,
    asset_index: &str,
    natives_dir: &Path,
    libraries_dir: &Path,
    classpath: &str,
) -> String {
    s.replace("${auth_player_name}", username)
        .replace("${version_name}", version_id)
        .replace("${game_directory}", &game_dir.to_string_lossy())
        .replace("${assets_root}", &assets_dir.to_string_lossy())
        .replace("${assets_index_name}", asset_index)
        .replace("${auth_uuid}", uuid)
        .replace("${auth_access_token}", access_token)
        .replace("${user_type}", user_type)
        .replace("${clientid}", "0")
        .replace("${auth_xuid}", "0")
        .replace("${version_type}", "TsuruLauncherRS")
        .replace("${user_properties}", "{}")
        .replace("${natives_directory}", &natives_dir.to_string_lossy())
        .replace("${launcher_name}", "TsuruLauncherRS")
        .replace("${launcher_version}", "2.0.1")
        .replace("${classpath}", classpath)
        .replace("${library_directory}", &libraries_dir.to_string_lossy())
        .replace("${classpath_separator}", ";")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quickplay_version_detection_handles_legacy_modern_and_year_schemes() {
        assert!(is_legacy_quickplay_mc("1.8.9"));
        assert!(is_legacy_quickplay_mc("1.12.2"));
        assert!(is_legacy_quickplay_mc("1.19.4"));
        assert!(!is_legacy_quickplay_mc("1.20"));
        assert!(!is_legacy_quickplay_mc("1.20.4"));
        assert!(!is_legacy_quickplay_mc("1.21.4"));
        assert!(!is_legacy_quickplay_mc("26.4.1"));
    }

    #[test]
    fn split_host_port_extracts_defaults_and_custom_ports() {
        assert_eq!(split_host_port("mc.hypixel.net"), ("mc.hypixel.net".into(), "25565".into()));
        assert_eq!(split_host_port("play.example.com:25566"), ("play.example.com".into(), "25566".into()));
    }

    #[test]
    fn maven_coord_key_dedups_different_versions_keeps_classifiers() {
        assert_eq!(
            maven_coord_key("com.google.guava:guava:33.6.0-jre"),
            maven_coord_key("com.google.guava:guava:33.8.0-jre")
        );
        assert_ne!(
            maven_coord_key("com.mojang:jtracy:1.14.42"),
            maven_coord_key("com.mojang:jtracy:1.14.42:natives-windows")
        );
    }
}
