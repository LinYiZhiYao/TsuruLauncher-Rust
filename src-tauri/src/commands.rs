use crate::core::ai_tools::{self, AiToolInfo};
use crate::core::auth::{self, AccountKind};
use crate::core::bisect::{self, BisectSession};
use crate::core::config::{self, InstanceProfile, LauncherConfig};
use crate::core::crash::{self, CrashDiagnosis, LatestCrashFile};
use crate::core::dl_cancel::CancelRegistry;
use crate::core::fps_doctor::{self, FpsDoctorReport};
use crate::core::game_options::{self, GameOptionsDto};
use crate::core::importer::{self, ExternalProfile, ImportSummary};
use crate::core::java::{self, JavaRuntime};
use crate::core::loader::{self, LoaderKind, LoaderVersionItem, UpdateCheckResult};
use crate::core::minecraft::{self, LaunchRequest, LiveProcessBuffer, LocalInstance};
use crate::core::modrinth::{
    self, ProjectDetail, ProjectKind, ProjectVersion, ResolvedDependency, ResourceSource,
    SearchFilter, SearchResult,
};
use crate::core::mods::{self, ContentSubTab, GenericContentItem, ModAuditReport, ModJarInfo, SavedWorld};
use crate::core::mojang::{self, ManifestVersion};
use crate::core::nbt::{self, NbtInspectResult};
use crate::core::p2p::{self, DetectedLanWorld, InvitePreviewDto, P2pRuntime, P2pStatusDto, RelayNodeProbe};
use crate::core::parity_services::{
    self, MinecraftNewsItem, ModUpdateCandidate, ModUpdatePreviewReport,
};
use crate::core::quiz::{self, ExamPaper, PythonRunResult, QuizBank, QuizProgress};
use crate::core::server_ping::{self, SavedServer, ServerStatus};
use crate::core::share_code::{
    self, ShareCodePreview, ShareExportResult, ShareModEntry, StarterRecipeBundle,
};
use crate::core::skin;
use crate::core::storage::{self, StorageReport};
use crate::core::telemetry::{self, TelemetryReport};
use crate::core::updater;
use crate::core::win_dialog;
use crate::core::world_tools::{
    self, ConfigFileEntry, InstanceDiffReport, RichResourcePack, RichWorldInfo, ScreenshotItem,
    WorldBackupInfo,
};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use image::{codecs::png::PngEncoder, ColorType, ImageEncoder};
use serde::Serialize;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use sysinfo::System;
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(Debug, Clone, Serialize, Default)]
pub struct CliBootstrap {
    pub page: Option<String>,
    pub theme: Option<String>,
    pub accent: Option<String>,
    pub no_splash: bool,
    pub splash_hold: bool,
    pub open_account: bool,
    pub home_grid: bool,
    pub home_edit: bool,
    pub skin_official: bool,
    pub vs_tab: Option<String>,
    pub vs_sub: Option<String>,
    pub lab_tool: Option<String>,
    pub quiz_mode: Option<String>,
    pub open_detail: bool,
    pub open_palette: bool,
    pub open_wizard: bool,
    pub open_servers: bool,
    pub open_telemetry: bool,
    pub open_fps_doctor: bool,
    pub open_storage: bool,
    pub open_recipes: bool,
    pub open_share: bool,
    pub open_importer: bool,
    pub open_shortcuts: bool,
    pub privacy: bool,
    pub launch_version: Option<String>,
    pub screenshot_path: Option<String>,
    pub screenshot_delay_ms: u64,
}

pub struct AppState {
    pub cfg: Mutex<LauncherConfig>,
    pub quiz_bank: QuizBank,
    pub quiz_progress: Mutex<QuizProgress>,
    pub live_process: Mutex<Option<Arc<Mutex<LiveProcessBuffer>>>>,
    pub live_pid: Mutex<Option<u32>>,
    pub killed_pids: Mutex<HashSet<u32>>,
    pub launch_logs: Mutex<Vec<String>>,
    pub p2p: Arc<Mutex<P2pRuntime>>,
    pub dl_cancels: CancelRegistry,
    pub cli: CliBootstrap,
    pub persist_config: bool,
}

impl AppState {
    pub fn new(cli: CliBootstrap) -> Self {
        let mut cfg = config::load_config();
        let persist_config = cli.screenshot_path.is_none();
        if let Some(ref t) = cli.theme {
            cfg.theme_mode = t.clone();
        }
        if let Some(ref a) = cli.accent {
            cfg.accent_color = a.clone();
        }
        if cli.home_grid {
            cfg.home_minimal = false;
        }
        if cli.privacy {
            cfg.privacy_mode = true;
            cfg.background_image_path.clear();
        }
        Self {
            cfg: Mutex::new(cfg),
            quiz_bank: QuizBank::load(),
            quiz_progress: Mutex::new(quiz::load_progress()),
            live_process: Mutex::new(None),
            live_pid: Mutex::new(None),
            killed_pids: Mutex::new(HashSet::new()),
            launch_logs: Mutex::new(vec![
                "[Tsuru] Rust + Tauri v2 原生引擎初始化完成，等待启动游戏实例...".into(),
            ]),
            p2p: Arc::new(Mutex::new(P2pRuntime::default())),
            dl_cancels: CancelRegistry::new(),
            cli,
            persist_config,
        }
    }

    pub fn save_if_allowed(&self, cfg: &LauncherConfig) {
        if self.persist_config {
            config::save_config(cfg);
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SkinDto {
    pub name: String,
    pub path: Option<String>,
    pub is_official: bool,
    pub is_account: bool,
    pub is_current_account: bool,
    pub default_slim: bool,
    pub texture_data_url: String,
    pub thumb_data_url: String,
    pub avatar_data_url: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct BootstrapPayload {
    pub cfg: LauncherConfig,
    pub total_ram_mb: u64,
    pub used_ram_mb: u64,
    pub os_accent_hex: Option<String>,
    pub all_game_dirs: Vec<(String, String)>,
    pub python_exe: Option<String>,
    pub ai_tools: Vec<AiToolInfo>,
    pub quiz_progress: QuizProgress,
    pub quiz_total: usize,
    pub quiz_real_count: usize,
    pub running_pid: Option<u32>,
    pub launch_logs: Vec<String>,
    pub cli: CliBootstrap,
}

#[derive(Debug, Clone, Serialize)]
pub struct LocalEnvPayload {
    pub instances: Vec<LocalInstance>,
    pub javas: Vec<JavaRuntime>,
    pub skins: Vec<SkinDto>,
    pub worlds: Vec<SavedWorld>,
    pub mods: Vec<ModJarInfo>,
    pub wallpaper_data_url: Option<String>,
    pub cache_bytes: u64,
    pub selected_version: String,
    pub all_game_dirs: Vec<(String, String)>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DetailPayload {
    pub project: ProjectDetail,
    pub versions: Vec<ProjectVersion>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CrashReportPayload {
    pub diagnoses: Vec<CrashDiagnosis>,
    pub key_exception: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LaunchEventPayload {
    pub pid: u32,
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LaunchPerfPayload {
    pub pid: u32,
    pub instance_id: String,
    pub rss_mb: u64,
    pub cpu_pct: f32,
    pub uptime_secs: u64,
    pub peak_ram_mb: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct LaunchExitPayload {
    pub pid: u32,
    pub exit_code: i32,
    pub elapsed_secs: u64,
    pub tail: String,
    pub was_killed: bool,
}

fn encode_rgba_png_data_url(w: u32, h: u32, rgba: &[u8]) -> String {
    let mut out = Vec::with_capacity((w * h) as usize);
    let enc = PngEncoder::new(&mut out);
    if enc.write_image(rgba, w, h, ColorType::Rgba8.into()).is_ok() {
        format!("data:image/png;base64,{}", B64.encode(&out))
    } else {
        String::new()
    }
}

fn file_to_image_data_url(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("png")
        .to_ascii_lowercase();
    let mime = match ext.as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        _ => "image/png",
    };
    Some(format!("data:{};base64,{}", mime, B64.encode(&bytes)))
}

fn build_skin_dtos(username: &str) -> Vec<SkinDto> {
    skin::load_saved_skins(username)
        .into_iter()
        .map(|sk| {
            let tex_url = sk
                .png_bytes()
                .ok()
                .map(|b| format!("data:image/png;base64,{}", B64.encode(&b)))
                .unwrap_or_default();
            let (tw, th, ref tr) = sk.preview_rgba;
            let thumb_url = encode_rgba_png_data_url(tw, th, tr);
            let (aw, ah, ar) = skin::render_head_avatar_rgba(&sk.texture);
            let avatar_url = encode_rgba_png_data_url(aw, ah, &ar);
            SkinDto {
                name: sk.name,
                path: sk.path.map(|p| p.to_string_lossy().to_string()),
                is_official: sk.is_official,
                is_account: sk.is_account,
                is_current_account: sk.is_current_account,
                default_slim: sk.default_slim,
                texture_data_url: tex_url,
                thumb_data_url: thumb_url,
                avatar_data_url: avatar_url,
            }
        })
        .collect()
}

fn resolve_game_dir(cfg: &LauncherConfig, instance_id: &str) -> PathBuf {
    let mc_dir = PathBuf::from(&cfg.game_path);
    if cfg.version_isolation && world_tools::is_safe_single_segment(instance_id) {
        let vdir = mc_dir.join("versions").join(instance_id);
        if vdir.is_dir() {
            return vdir;
        }
    }
    mc_dir
}

fn effective_alloc_ram_mb(cfg: &LauncherConfig, prof: &InstanceProfile) -> u32 {
    if prof.custom_memory {
        prof.max_ram_mb
    } else if cfg.auto_memory {
        let mut sys = System::new();
        sys.refresh_memory();
        let total_ram_mb = sys.total_memory() / (1024 * 1024);
        ((total_ram_mb / 3).clamp(2048, 8192)) as u32
    } else {
        cfg.max_ram_mb
    }
}

fn probe_java_major_fast(path: &Path, javas: &[JavaRuntime]) -> u32 {
    if let Some(found) = javas.iter().find(|j| {
        j.path
            .to_string_lossy()
            .eq_ignore_ascii_case(&path.to_string_lossy())
    }) {
        return found.major;
    }
    java::probe_java(path).map(|r| r.major).unwrap_or(0)
}

/// Resolves a version-compatible Java runtime for an instance.
/// Never blindly launches a Java 25 game with Java 21 or MC 1.8.9 with Java 21!
fn resolve_instance_java(
    cfg: &LauncherConfig,
    prof: &InstanceProfile,
    required_java: u32,
    javas: &[JavaRuntime],
) -> Result<(PathBuf, u32), String> {
    let mut mismatch_hint: Option<u32> = None;

    if prof.custom_java && !prof.java_path.trim().is_empty() {
        let p = PathBuf::from(prof.java_path.trim());
        if p.is_file() {
            let maj = probe_java_major_fast(&p, javas);
            if java::is_java_compatible(maj, required_java) || prof.ignore_java_warning {
                return Ok((p, maj));
            }
            if maj > 0 {
                mismatch_hint = Some(maj);
            }
        }
    }

    if !cfg.java_path.trim().is_empty() {
        let p = PathBuf::from(cfg.java_path.trim());
        if p.is_file() {
            let maj = probe_java_major_fast(&p, javas);
            if java::is_java_compatible(maj, required_java) {
                return Ok((p, maj));
            }
            if mismatch_hint.is_none() && maj > 0 {
                mismatch_hint = Some(maj);
            }
        }
    }

    if let Some(best) = java::pick_best_java(javas, required_java) {
        let maj = probe_java_major_fast(&best, javas);
        return Ok((best, maj));
    }

    if prof.ignore_java_warning {
        if !prof.java_path.trim().is_empty() && Path::new(prof.java_path.trim()).is_file() {
            let p = PathBuf::from(prof.java_path.trim());
            let maj = probe_java_major_fast(&p, javas);
            return Ok((p, maj));
        }
        if !cfg.java_path.trim().is_empty() && Path::new(cfg.java_path.trim()).is_file() {
            let p = PathBuf::from(cfg.java_path.trim());
            let maj = probe_java_major_fast(&p, javas);
            return Ok((p, maj));
        }
    }

    let mut uniq_majors: Vec<u32> = javas.iter().map(|j| j.major).collect();
    uniq_majors.sort_unstable();
    uniq_majors.dedup();
    let detected = if uniq_majors.is_empty() {
        "未检测到任何 Java".to_string()
    } else {
        uniq_majors
            .iter()
            .map(|m| format!("Java {}", m))
            .collect::<Vec<_>>()
            .join(" / ")
    };
    if let Some(m) = mismatch_hint {
        Err(format!(
            "当前配置的是 Java {}，但此实例需要 Java {}+（本机已检测到：{}），请一键安装 JRE {}",
            m, required_java, detected, required_java
        ))
    } else {
        Err(format!(
            "未找到适配 Java {} 的运行时（本机已检测到：{}），请点击一键下载 Adoptium JRE {}",
            required_java, detected, required_java
        ))
    }
}

fn escape_cmd_echo(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\r' | '\n' => out.push(' '),
            '%' => out.push_str("%%"),
            '^' | '&' | '|' | '<' | '>' => {
                out.push('^');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    out
}

pub fn open_shell_target(target: impl AsRef<std::ffi::OsStr>) {
    let s = target.as_ref().to_string_lossy();
    win_dialog::shell_open(&s);
}

// ── 1. BOOTSTRAP, CONFIG & ENVIRONMENT ───────────────────────────────────────

#[tauri::command]
pub fn get_bootstrap(state: State<'_, AppState>) -> BootstrapPayload {
    let mut sys = System::new();
    sys.refresh_memory();
    let cfg = state.cfg.lock().unwrap().clone();
    let all_game_dirs = cfg.all_game_dirs();
    BootstrapPayload {
        cfg,
        total_ram_mb: sys.total_memory() / (1024 * 1024),
        used_ram_mb: sys.used_memory() / (1024 * 1024),
        os_accent_hex: win_dialog::read_windows_accent_hex(),
        all_game_dirs,
        python_exe: quiz::detect_python_exe(),
        ai_tools: ai_tools::probe_local_ai_tools(),
        quiz_progress: state.quiz_progress.lock().unwrap().clone(),
        quiz_total: state.quiz_bank.total_count(),
        quiz_real_count: state.quiz_bank.real_exam_count(),
        running_pid: *state.live_pid.lock().unwrap(),
        launch_logs: state.launch_logs.lock().unwrap().clone(),
        cli: state.cli.clone(),
    }
}

#[tauri::command]
pub async fn scan_local_env(state: State<'_, AppState>) -> Result<LocalEnvPayload, String> {
    let cfg_snap = state.cfg.lock().unwrap().clone();
    let game_path = PathBuf::from(&cfg_snap.game_path);
    let username = cfg_snap.username.clone();
    let bg_path = cfg_snap.background_image_path.clone();
    let sel_ver = cfg_snap.selected_version.clone();
    let iso = cfg_snap.version_isolation;

    let res = tokio::task::spawn_blocking(move || {
        java::invalidate_java_cache();
        let instances = minecraft::scan_local_instances(&game_path);
        let javas = java::detect_java_runtimes(&game_path);
        let skins = build_skin_dtos(&username);
        let resolved_sel = if !sel_ver.is_empty()
            && instances.iter().any(|i| !i.is_broken && i.id == sel_ver)
        {
            sel_ver
        } else {
            instances
                .iter()
                .find(|i| !i.is_broken)
                .map(|i| i.id.clone())
                .unwrap_or_default()
        };
        let eff_dir = if iso && !resolved_sel.is_empty() {
            game_path.join("versions").join(&resolved_sel)
        } else {
            game_path.clone()
        };
        let mut worlds = mods::scan_recent_worlds(&eff_dir);
        if worlds.is_empty() && eff_dir != game_path {
            worlds = mods::scan_recent_worlds(&game_path);
        }
        let mut found_mods = mods::scan_mods_dir(&eff_dir.join("mods"));
        if found_mods.is_empty() && eff_dir != game_path {
            found_mods = mods::scan_mods_dir(&game_path.join("mods"));
        }
        let wp_data = if !bg_path.trim().is_empty() && Path::new(&bg_path).is_file() {
            file_to_image_data_url(Path::new(&bg_path))
        } else {
            None
        };
        let cache_bytes = mods::disk_cache_size_bytes();
        (instances, javas, skins, worlds, found_mods, wp_data, cache_bytes, resolved_sel)
    })
    .await
    .map_err(|e| e.to_string())?;

    let (instances, javas, skins, worlds, mods_list, wallpaper_data_url, cache_bytes, selected_version) = res;
    let all_game_dirs = {
        let mut g = state.cfg.lock().unwrap();
        if !selected_version.is_empty() && g.selected_version != selected_version {
            g.selected_version = selected_version.clone();
            state.save_if_allowed(&g);
        }
        g.all_game_dirs()
    };

    Ok(LocalEnvPayload {
        instances,
        javas,
        skins,
        worlds,
        mods: mods_list,
        wallpaper_data_url,
        cache_bytes,
        selected_version,
        all_game_dirs,
    })
}

#[tauri::command]
pub fn save_config(cfg: LauncherConfig, state: State<'_, AppState>) -> LauncherConfig {
    let mut c = cfg;
    {
        let prev = state.cfg.lock().unwrap();
        // Preserve backend-authoritative playtime stats and fresh OAuth tokens against stale frontend snapshots
        c.total_launches = c.total_launches.max(prev.total_launches);
        c.total_play_seconds = c.total_play_seconds.max(prev.total_play_seconds);
        c.last_launch_unix = c.last_launch_unix.max(prev.last_launch_unix);
        for (k, v) in &prev.instance_last_played {
            let entry = c.instance_last_played.entry(k.clone()).or_insert(0);
            if *v > *entry {
                *entry = *v;
            }
        }
        for acc in &mut c.accounts {
            if let Some(old) = prev.accounts.iter().find(|o| {
                o.key().eq_ignore_ascii_case(&acc.key())
                    || (o.username.eq_ignore_ascii_case(&acc.username)
                        && o.kind == acc.kind
                        && o.yggdrasil_server.eq_ignore_ascii_case(&acc.yggdrasil_server))
            }) {
                if acc.access_token.is_empty() && !old.access_token.is_empty() {
                    acc.access_token = old.access_token.clone();
                }
                if acc.refresh_token.is_empty() && !old.refresh_token.is_empty() {
                    acc.refresh_token = old.refresh_token.clone();
                }
                if acc.client_token.is_empty() && !old.client_token.is_empty() {
                    acc.client_token = old.client_token.clone();
                }
                if old.expiry_unix > acc.expiry_unix {
                    acc.expiry_unix = old.expiry_unix;
                    if !old.access_token.is_empty() {
                        acc.access_token = old.access_token.clone();
                    }
                    if !old.refresh_token.is_empty() {
                        acc.refresh_token = old.refresh_token.clone();
                    }
                }
            }
        }
    }
    c.sync_active_account_fields();
    state.save_if_allowed(&c);
    *state.cfg.lock().unwrap() = c.clone();
    c
}

#[tauri::command]
pub fn read_wallpaper_data_url(path: String) -> Option<String> {
    if path.trim().is_empty() {
        return None;
    }
    file_to_image_data_url(Path::new(&path))
}

#[tauri::command]
pub fn load_instance_profile(instance_id: String, state: State<'_, AppState>) -> InstanceProfile {
    if !world_tools::is_safe_single_segment(&instance_id) {
        return InstanceProfile::default();
    }
    let cfg = state.cfg.lock().unwrap();
    let vdir = PathBuf::from(&cfg.game_path).join("versions").join(&instance_id);
    config::load_instance_profile(&vdir)
}

#[tauri::command]
pub fn save_instance_profile(instance_id: String, profile: InstanceProfile, state: State<'_, AppState>) {
    if !world_tools::is_safe_single_segment(&instance_id) {
        return;
    }
    let cfg = state.cfg.lock().unwrap();
    if state.persist_config {
        let vdir = PathBuf::from(&cfg.game_path).join("versions").join(&instance_id);
        config::save_instance_profile(&vdir, &profile);
    }
}

#[tauri::command]
pub async fn fetch_minecraft_news() -> Vec<MinecraftNewsItem> {
    parity_services::fetch_minecraft_news().await
}

#[tauri::command]
pub fn clear_disk_cache() -> Result<u64, String> {
    mods::clear_disk_cache()
}

#[tauri::command]
pub async fn check_github_update() -> Result<UpdateCheckResult, String> {
    loader::check_github_update("v2.0.4").await
}

#[tauri::command]
pub fn open_external(target: String) {
    open_shell_target(target);
}

#[tauri::command]
pub async fn pick_file_dialog(title: String, filter: String) -> Option<String> {
    tokio::task::spawn_blocking(move || win_dialog::pick_file(&title, &filter))
        .await
        .ok()
        .flatten()
        .map(|p| p.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn pick_folder_dialog(description: String) -> Option<String> {
    tokio::task::spawn_blocking(move || win_dialog::pick_folder(&description))
        .await
        .ok()
        .flatten()
        .map(|p| p.to_string_lossy().to_string())
}

// ── 2. MULTI-ACCOUNT & REAL AUTH (DPAPI ENCRYPTED) ───────────────────────────

#[tauri::command]
pub fn open_microsoft_auth_browser() -> String {
    let url = auth::microsoft_authorize_url();
    open_shell_target(&url);
    url
}

#[tauri::command]
pub async fn login_microsoft(raw_code_or_url: String, state: State<'_, AppState>) -> Result<LauncherConfig, String> {
    let acc = auth::complete_microsoft_login(&raw_code_or_url).await?;
    let sync_acc = acc.clone();
    let cfg_out = {
        let mut g = state.cfg.lock().unwrap();
        g.upsert_account(acc);
        state.save_if_allowed(&g);
        g.clone()
    };
    tokio::spawn(async move {
        let _ = skin::fetch_account_skin(&sync_acc).await;
    });
    Ok(cfg_out)
}

#[tauri::command]
pub async fn test_yggdrasil_server(url: String) -> Result<String, String> {
    parity_services::test_yggdrasil_server(&url).await
}

#[tauri::command]
pub async fn login_yggdrasil(
    server: String,
    username: String,
    password: String,
    state: State<'_, AppState>,
) -> Result<LauncherConfig, String> {
    let acc = auth::login_yggdrasil(&server, &username, &password).await?;
    let sync_acc = acc.clone();
    let cfg_out = {
        let mut g = state.cfg.lock().unwrap();
        g.upsert_account(acc);
        state.save_if_allowed(&g);
        g.clone()
    };
    tokio::spawn(async move {
        let _ = skin::fetch_account_skin(&sync_acc).await;
    });
    Ok(cfg_out)
}

#[tauri::command]
pub fn create_offline_account(username: String, state: State<'_, AppState>) -> Result<LauncherConfig, String> {
    let acc = auth::create_offline_account(&username)?;
    let mut g = state.cfg.lock().unwrap();
    g.upsert_account(acc);
    state.save_if_allowed(&g);
    Ok(g.clone())
}

#[tauri::command]
pub fn switch_account(key: String, state: State<'_, AppState>) -> LauncherConfig {
    let mut g = state.cfg.lock().unwrap();
    if let Some(found) = g.accounts.iter().find(|a| config::account_matches_key(a, &key)) {
        g.current_account_key = found.key();
        g.sync_active_account_fields();
        state.save_if_allowed(&g);
    }
    g.clone()
}

#[tauri::command]
pub fn delete_account(key: String, state: State<'_, AppState>) -> LauncherConfig {
    let mut g = state.cfg.lock().unwrap();
    g.accounts.retain(|a| !config::account_matches_key(a, &key));
    if !g.accounts.iter().any(|a| config::account_matches_key(a, &g.current_account_key)) {
        g.current_account_key.clear();
    }
    g.sync_active_account_fields();
    state.save_if_allowed(&g);
    g.clone()
}

#[tauri::command]
pub async fn export_accounts_dialog(state: State<'_, AppState>) -> Result<usize, String> {
    let accounts = state.cfg.lock().unwrap().accounts.clone();
    let out = tokio::task::spawn_blocking(|| {
        win_dialog::save_file("导出账号备份", "JSON 文件 (*.json)|*.json", "tsuru_accounts_backup.json")
    })
    .await
    .map_err(|e| e.to_string())?;
    let Some(path) = out else { return Ok(0); };
    parity_services::export_accounts_backup(&accounts, &path)
}

#[tauri::command]
pub async fn import_accounts_dialog(state: State<'_, AppState>) -> Result<(LauncherConfig, usize), String> {
    let inp = tokio::task::spawn_blocking(|| {
        win_dialog::pick_file("导入账号备份", "JSON 文件 (*.json)|*.json")
    })
    .await
    .map_err(|e| e.to_string())?;
    let Some(path) = inp else {
        return Ok((state.cfg.lock().unwrap().clone(), 0));
    };
    let list = parity_services::import_accounts_backup(&path)?;
    let n = list.len();
    let mut g = state.cfg.lock().unwrap();
    for mut acc in list {
        if let Some(existing) = g.accounts.iter().find(|a| {
            a.key().eq_ignore_ascii_case(&acc.key())
                || (a.username.eq_ignore_ascii_case(&acc.username)
                    && a.kind == acc.kind
                    && a.yggdrasil_server.eq_ignore_ascii_case(&acc.yggdrasil_server))
        }) {
            if acc.access_token.is_empty() {
                acc.access_token = existing.access_token.clone();
            }
            if acc.refresh_token.is_empty() {
                acc.refresh_token = existing.refresh_token.clone();
            }
            if acc.client_token.is_empty() {
                acc.client_token = existing.client_token.clone();
            }
            if acc.expiry_unix == 0 {
                acc.expiry_unix = existing.expiry_unix;
            }
        }
        g.upsert_account(acc);
    }
    state.save_if_allowed(&g);
    Ok((g.clone(), n))
}

// ── 3. GAME LAUNCH, LIVE LOGS, MCLO.GS & SERVER PING ─────────────────────────

#[tauri::command]
pub async fn launch_instance(
    version_id: String,
    quick_play_server: Option<String>,
    quick_play_world: Option<String>,
    dl_id: Option<u32>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(u32, String), String> {
    let cfg = state.cfg.lock().unwrap().clone();
    if cfg.accounts.is_empty() {
        return Err("请先在右侧账号栏添加并登录账号".into());
    }
    let mc_dir = PathBuf::from(&cfg.game_path);
    let prep = tokio::task::spawn_blocking({
        let cfg = cfg.clone();
        let mc_dir = mc_dir.clone();
        let version_id = version_id.clone();
        move || -> Result<(LocalInstance, InstanceProfile, PathBuf, u32, u32, serde_json::Value, Option<serde_json::Value>), String> {
            let instances = minecraft::scan_local_instances(&mc_dir);
            let inst = instances
                .iter()
                .find(|i| !i.is_broken && i.id == version_id)
                .cloned()
                .ok_or_else(|| format!("未找到有效版本: {}", version_id))?;

            let javas = java::detect_java_runtimes(&mc_dir);
            let prof = config::load_instance_profile(&inst.version_dir);
            let (chosen_java, java_major) =
                resolve_instance_java(&cfg, &prof, inst.required_java, &javas)?;
            let max_ram = effective_alloc_ram_mb(&cfg, &prof);

            let versions_dir = mc_dir.join("versions");
            let child_json_path = inst.version_dir.join(format!("{}.json", inst.id));
            let child_raw = std::fs::read_to_string(&child_json_path)
                .map_err(|e| format!("无法读取版本清单 {}: {}", child_json_path.display(), e))?;
            let child_json: serde_json::Value = serde_json::from_str(&child_raw)
                .map_err(|e| format!("版本清单 JSON 解析失败: {}", e))?;
            let parent_json = child_json
                .get("inheritsFrom")
                .and_then(|v| v.as_str())
                .and_then(|pid| {
                    let p = versions_dir.join(pid).join(format!("{}.json", pid));
                    std::fs::read_to_string(&p)
                        .ok()
                        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
                });

            Ok((inst, prof, chosen_java, java_major, max_ram, child_json, parent_json))
        }
    })
    .await
    .map_err(|e| e.to_string())??;

    let (inst, prof, chosen_java, java_major, max_ram, child_json, parent_json) = prep;

    // Auto-verify & concurrently repair missing libraries/assets (<5ms no-op when already complete!)
    if !prof.skip_integrity_check {
        let prefer_mirror = cfg.download_source != "official";
        let (cancel, _cancel_guard) = state.dl_cancels.register(dl_id);
        let app_emit = app.clone();
        let inst_label = inst.id.clone();
        let emit_prog = move |prog: mojang::MojangDlProgress| {
            if let Some(msg) = prog.log_line {
                let stamped = format!("[{}] [STATUS] {}", chrono::Local::now().format("%H:%M:%S"), msg);
                if let Some(st) = app_emit.try_state::<AppState>() {
                    let mut logs = st.launch_logs.lock().unwrap();
                    logs.push(stamped.clone());
                    if logs.len() > 3000 {
                        let drop_n = logs.len() - 3000;
                        logs.drain(0..drop_n);
                    }
                }
                let _ = app_emit.emit(
                    "launch-log",
                    LaunchEventPayload {
                        pid: 0,
                        lines: vec![stamped],
                    },
                );
            }
            if let Some(id) = dl_id {
                let _ = app_emit.emit(
                    "dl-progress",
                    DlProgressPayload {
                        dl_id: id,
                        downloaded_bytes: prog.downloaded_bytes,
                        total_bytes: prog.total_bytes,
                        speed_kbps: prog.speed_kbps,
                        stage: Some(prog.stage),
                        percent: Some(prog.percent),
                        auto_title: Some(format!("核心补全 · {}", inst_label)),
                        auto_subtitle: Some("启动前自动补齐缺失依赖库与资源文件".into()),
                    },
                );
            }
        };
        let (repaired_libs, repaired_assets) = mojang::ensure_instance_files(
            &mc_dir,
            &inst.id,
            &child_json,
            parent_json.as_ref(),
            prefer_mirror,
            cancel,
            emit_prog,
        )
        .await?;
        if repaired_libs > 0 || repaired_assets > 0 {
            let done_line = format!(
                "[{}] [STATUS] 完整性补全完成（补齐 {} 个依赖库、{} 个资源文件），正在拉起 Java {}...",
                chrono::Local::now().format("%H:%M:%S"),
                repaired_libs,
                repaired_assets,
                java_major
            );
            {
                let mut logs = state.launch_logs.lock().unwrap();
                logs.push(done_line.clone());
            }
            let _ = app.emit(
                "launch-log",
                LaunchEventPayload {
                    pid: 0,
                    lines: vec![done_line],
                },
            );
        }
    }

    let req = LaunchRequest {
        minecraft_dir: mc_dir,
        version_id: inst.id.clone(),
        java_path: chosen_java,
        java_major,
        account: cfg.active_account(),
        min_ram_mb: cfg.min_ram_mb,
        max_ram_mb: max_ram,
        version_isolation: cfg.version_isolation,
        use_generational_zgc: cfg.use_generational_zgc,
        window_fullscreen: if prof.custom_window { prof.fullscreen } else { cfg.window_fullscreen },
        window_maximize: if prof.custom_window { prof.maximize } else { cfg.window_maximize },
        window_width: if prof.custom_window { prof.width } else { cfg.window_width },
        window_height: if prof.custom_window { prof.height } else { cfg.window_height },
        window_title: if prof.custom_window && !prof.window_title.trim().is_empty() {
            prof.window_title.clone()
        } else {
            cfg.window_title.clone()
        },
        quick_play_server,
        quick_play_world,
        extra_jvm_args: if prof.custom_jvm_args { prof.jvm_args.clone() } else { cfg.extra_jvm_args.clone() },
        extra_game_args: if !prof.extra_game_args.trim().is_empty() {
            prof.extra_game_args.clone()
        } else {
            cfg.extra_game_args.clone()
        },
        env_vars: if prof.custom_env_vars { prof.env_vars.clone() } else { cfg.env_vars.clone() },
        pre_launch_cmd: if prof.custom_hooks { prof.pre_launch_cmd.clone() } else { cfg.pre_launch_cmd.clone() },
        post_exit_cmd: if prof.custom_hooks { prof.post_exit_cmd.clone() } else { cfg.post_exit_cmd.clone() },
        hook_timeout_secs: if prof.custom_hooks { prof.hook_timeout_secs } else { cfg.hook_timeout_secs },
    };

    let outcome = minecraft::launch_instance(req).await?;
    let pid = outcome.pid;
    let preview = outcome.command_preview.clone();
    let buf = outcome.log_buffer.clone();

    let updated_cfg = {
        let mut g = state.cfg.lock().unwrap();
        g.selected_version = inst.id.clone();
        g.total_launches += 1;
        let now_unix = chrono::Utc::now().timestamp();
        g.last_launch_unix = now_unix;
        g.instance_last_played.insert(inst.id.clone(), now_unix);
        if let Some(refreshed) = outcome.refreshed_account {
            g.upsert_account(refreshed);
        }
        state.save_if_allowed(&g);
        g.clone()
    };
    let _ = app.emit("config-updated", &updated_cfg);
    *state.live_pid.lock().unwrap() = Some(pid);
    *state.live_process.lock().unwrap() = Some(buf.clone());
    let init_lines = outcome.initial_logs.clone();
    {
        let mut logs = state.launch_logs.lock().unwrap();
        logs.extend(outcome.initial_logs);
    }
    let _ = app.emit("launch-log", LaunchEventPayload { pid, lines: init_lines });

    if cfg.launcher_visibility == "hide" {
        if let Some(w) = app.get_webview_window("main") {
            let _ = w.minimize();
        }
    } else if cfg.launcher_visibility == "close" {
        if let Some(w) = app.get_webview_window("main") {
            let _ = w.close();
        }
    }

    // Background log stream, live CPU/RAM telemetry HUD & exit monitor pushing live events to WebView2!
    let app_handle = app.clone();
    let sess_inst_id = inst.id.clone();
    let sess_mc_ver = inst.mc_version.clone();
    let sess_loader = inst.loader.clone();
    let sess_started = chrono::Utc::now().timestamp();
    tokio::spawn(async move {
        let mut last_total = 0usize;
        let mut tick: u32 = 0;
        let mut peak_ram_mb: u64 = 0;
        let mut perf_sys = System::new();
        let sys_pid = sysinfo::Pid::from_u32(pid);
        loop {
            tokio::time::sleep(std::time::Duration::from_millis(450)).await;
            tick = tick.wrapping_add(1);
            let (new_lines, exited, exit_code, elapsed_secs, tail) = {
                let g = buf.lock().unwrap();
                let (nl, next_total) = g.lines_since(last_total);
                last_total = next_total;
                let tail = if g.exited {
                    g.lines
                        .iter()
                        .rev()
                        .take(28)
                        .cloned()
                        .collect::<Vec<_>>()
                        .into_iter()
                        .rev()
                        .collect::<Vec<_>>()
                        .join("\n")
                } else {
                    String::new()
                };
                (nl, g.exited, g.exit_code.unwrap_or(-1), g.elapsed_secs, tail)
            };
            if !new_lines.is_empty() {
                if let Some(st) = app_handle.try_state::<AppState>() {
                    let mut logs = st.launch_logs.lock().unwrap();
                    logs.extend(new_lines.clone());
                    if logs.len() > 3000 {
                        let drop_n = logs.len() - 3000;
                        logs.drain(0..drop_n);
                    }
                }
                let _ = app_handle.emit("launch-log", LaunchEventPayload { pid, lines: new_lines });
            }
            if !exited && tick % 5 == 0 {
                perf_sys.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[sys_pid]), true);
                if let Some(p) = perf_sys.process(sys_pid) {
                    let rss_mb = p.memory() / (1024 * 1024);
                    if rss_mb > peak_ram_mb {
                        peak_ram_mb = rss_mb;
                    }
                    let cpu_pct = p.cpu_usage();
                    let uptime = (chrono::Utc::now().timestamp() - sess_started).max(0) as u64;
                    let _ = app_handle.emit(
                        "launch-perf",
                        LaunchPerfPayload {
                            pid,
                            instance_id: sess_inst_id.clone(),
                            rss_mb,
                            cpu_pct,
                            uptime_secs: uptime,
                            peak_ram_mb,
                        },
                    );
                }
            }
            if exited {
                let mut was_killed = false;
                if let Some(st) = app_handle.try_state::<AppState>() {
                    was_killed = st.killed_pids.lock().unwrap().remove(&pid);
                    {
                        let mut lp = st.live_pid.lock().unwrap();
                        if *lp == Some(pid) {
                            *lp = None;
                            *st.live_process.lock().unwrap() = None;
                        }
                    }
                    let cfg_snap = {
                        let mut cfg = st.cfg.lock().unwrap();
                        cfg.total_play_seconds += elapsed_secs;
                        st.save_if_allowed(&cfg);
                        cfg.clone()
                    };
                    let _ = app_handle.emit("config-updated", &cfg_snap);
                }
                telemetry::record_play_session(
                    &sess_inst_id,
                    &sess_mc_ver,
                    &sess_loader,
                    sess_started,
                    elapsed_secs,
                    if was_killed { 0 } else { exit_code },
                    peak_ram_mb,
                );
                let _ = app_handle.emit(
                    "launch-exit",
                    LaunchExitPayload {
                        pid,
                        exit_code,
                        elapsed_secs,
                        tail,
                        was_killed,
                    },
                );
                break;
            }
        }
    });

    Ok((pid, preview))
}

#[tauri::command]
pub fn clear_live_logs(state: State<'_, AppState>) {
    state.launch_logs.lock().unwrap().clear();
}

#[tauri::command]
pub async fn save_live_logs_dialog(state: State<'_, AppState>) -> Result<Option<String>, String> {
    let text = state.launch_logs.lock().unwrap().join("\n");
    let out = tokio::task::spawn_blocking(|| {
        win_dialog::save_file("导出实时启动日志", "日志文件 (*.log)|*.log|文本 (*.txt)|*.txt", "tsuru_launch.log")
    })
    .await
    .map_err(|e| e.to_string())?;
    if let Some(p) = out {
        std::fs::write(&p, text).map_err(|e| e.to_string())?;
        return Ok(Some(p.to_string_lossy().to_string()));
    }
    Ok(None)
}

#[tauri::command]
pub async fn upload_logs_mclogs(lines: Vec<String>) -> Result<String, String> {
    parity_services::upload_log_to_mclogs(&lines).await
}

#[tauri::command]
pub async fn upload_file_mclogs(path: String) -> Result<String, String> {
    if path.to_ascii_lowercase().ends_with(".gz") {
        return Err("暂不支持直接上传 .log.gz 压缩日志，请选择 latest.log 或先解压".into());
    }
    let bytes = std::fs::read(&path).map_err(|e| format!("读取日志文件失败: {}", e))?;
    let text = String::from_utf8_lossy(&bytes);
    let lines: Vec<String> = text.lines().map(|l| l.to_string()).collect();
    parity_services::upload_log_to_mclogs(&lines).await
}

#[tauri::command]
pub fn open_logs_dir() {
    let dir = config::tsuru_appdata_dir().join("logs");
    let _ = std::fs::create_dir_all(&dir);
    open_shell_target(dir);
}

#[tauri::command]
pub async fn ping_server(address: String) -> ServerStatus {
    server_ping::ping_server(&address).await
}

// ── 4. RESOURCES (MODRINTH / CURSEFORGE), DETAIL, TRANSLATE & INSTALL ────────

#[allow(clippy::too_many_arguments)]
#[tauri::command]
pub async fn search_resources(
    source: String,
    kind: String,
    query: String,
    category: String,
    env: String,
    game_version: String,
    sort: String,
    offset: usize,
    limit: usize,
    state: State<'_, AppState>,
) -> Result<SearchResult, String> {
    let (prefer_mcim, custom_api, cf_key) = {
        let g = state.cfg.lock().unwrap();
        (g.prefer_mcim_mirror, g.modrinth_api_url.clone(), g.curseforge_api_key.clone())
    };
    let src = if source.eq_ignore_ascii_case("curseforge") {
        ResourceSource::CurseForge
    } else {
        ResourceSource::Modrinth
    };
    let pk = match kind.to_ascii_lowercase().as_str() {
        "modpack" => ProjectKind::Modpack,
        "resourcepack" => ProjectKind::ResourcePack,
        "datapack" => ProjectKind::Datapack,
        "shader" => ProjectKind::Shader,
        _ => ProjectKind::Mod,
    };
    let filter = SearchFilter {
        query,
        category,
        env,
        game_version,
        sort,
        offset,
    };
    modrinth::search_projects_filtered(src, pk, filter, limit, prefer_mcim, &custom_api, &cf_key).await
}

#[tauri::command]
pub async fn get_resource_detail(project_id: String, state: State<'_, AppState>) -> Result<DetailPayload, String> {
    let (prefer_mcim, custom_api, cf_key) = {
        let g = state.cfg.lock().unwrap();
        (g.prefer_mcim_mirror, g.modrinth_api_url.clone(), g.curseforge_api_key.clone())
    };
    let (project, versions) =
        modrinth::fetch_project_detail_and_versions(&project_id, prefer_mcim, &custom_api, &cf_key).await?;
    Ok(DetailPayload { project, versions })
}

#[tauri::command]
pub async fn translate_text(text: String) -> Result<String, String> {
    parity_services::translate_to_zh(&text).await
}

#[derive(Debug, Clone, Serialize)]
pub struct DlProgressPayload {
    pub dl_id: u32,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub speed_kbps: f64,
    pub stage: Option<String>,
    pub percent: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_subtitle: Option<String>,
}

#[tauri::command]
pub fn cancel_download_task_cmd(dl_id: u32, state: State<'_, AppState>) -> bool {
    state.dl_cancels.cancel_one(dl_id)
}

#[tauri::command]
pub fn cancel_all_downloads_cmd(state: State<'_, AppState>) -> usize {
    state.dl_cancels.cancel_all()
}

#[allow(clippy::too_many_arguments)]
#[tauri::command]
pub async fn install_resource_file(
    file_url: String,
    filename: String,
    kind: String,
    instance_id: String,
    to_instance: bool,
    required_dep_ids: Vec<String>,
    download_deps: bool,
    dl_id: Option<u32>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let (cancel, _cancel_guard) = state.dl_cancels.register(dl_id);
    let (cfg, prefer_mcim, custom_api) = {
        let g = state.cfg.lock().unwrap();
        (g.clone(), g.prefer_mcim_mirror, g.modrinth_api_url.clone())
    };
    let pk = match kind.to_ascii_lowercase().as_str() {
        "modpack" => ProjectKind::Modpack,
        "resourcepack" => ProjectKind::ResourcePack,
        "datapack" => ProjectKind::Datapack,
        "shader" => ProjectKind::Shader,
        _ => ProjectKind::Mod,
    };
    let emit_prog = |downloaded_bytes: u64, total_bytes: u64, speed_kbps: f64| {
        if let Some(id) = dl_id {
            let _ = app.emit(
                "dl-progress",
                DlProgressPayload {
                    dl_id: id,
                    downloaded_bytes,
                    total_bytes,
                    speed_kbps,
                    stage: None,
                    percent: None,
                    auto_title: None,
                    auto_subtitle: None,
                },
            );
        }
    };
    // If installing a Modpack into the launcher, download `.mrpack` and import as a complete instance!
    if pk == ProjectKind::Modpack && to_instance {
        let tmp_dir = config::tsuru_local_cache_dir().join("mrpacks");
        let mrpack_path = modrinth::install_specific_file_streamed_cancellable(
            &file_url,
            &filename,
            ProjectKind::Modpack,
            &tmp_dir,
            prefer_mcim,
            Arc::clone(&cancel),
            emit_prog,
        )
        .await?;
        if cancel.is_cancelled() {
            let _ = std::fs::remove_file(&mrpack_path);
            return Err(crate::core::dl_cancel::CANCELLED_ERR.into());
        }
        let mc_dir = PathBuf::from(&cfg.game_path);
        let javas = java::detect_java_runtimes(&mc_dir);
        let java_opt = if !cfg.java_path.trim().is_empty() && Path::new(&cfg.java_path).is_file() {
            Some(PathBuf::from(&cfg.java_path))
        } else {
            java::pick_best_java(&javas, 21)
        };
        let (pack_name, count) =
            mods::import_mrpack(&mrpack_path, &mc_dir, prefer_mcim, java_opt.as_deref()).await?;
        {
            let mut g = state.cfg.lock().unwrap();
            g.selected_version = pack_name.clone();
            state.save_if_allowed(&g);
        }
        return Ok(format!("整合包实例 {} 已安装（含 {} 个模组/配置）", pack_name, count));
    }

    let target_dir = if to_instance {
        resolve_game_dir(&cfg, &instance_id)
    } else {
        dirs::download_dir().unwrap_or_else(|| config::tsuru_appdata_dir().join("downloads"))
    };
    let path = modrinth::install_specific_file_streamed_cancellable(
        &file_url,
        &filename,
        pk,
        &target_dir,
        prefer_mcim,
        Arc::clone(&cancel),
        emit_prog,
    )
    .await?;
    let mut deps_ok = 0usize;
    if to_instance && download_deps && !required_dep_ids.is_empty() {
        let (inst_mc_ver, inst_loader) = minecraft::scan_local_instances(&PathBuf::from(&cfg.game_path))
            .into_iter()
            .find(|i| !i.is_broken && i.id == instance_id)
            .map(|i| (i.mc_version, i.loader.to_ascii_lowercase()))
            .unwrap_or_default();
        for dep_id in required_dep_ids.iter().take(6) {
            if cancel.is_cancelled() {
                break;
            }
            if modrinth::install_latest_file(
                dep_id,
                ProjectKind::Mod,
                &target_dir,
                prefer_mcim,
                &custom_api,
                &inst_mc_ver,
                &inst_loader,
            )
            .await
            .is_ok()
            {
                deps_ok += 1;
            }
        }
    }
    if deps_ok > 0 {
        Ok(format!("{}（已自动拉取 {} 个前置依赖）", path.display(), deps_ok))
    } else {
        Ok(path.display().to_string())
    }
}

#[tauri::command]
pub async fn import_mrpack_cmd(path: Option<String>, state: State<'_, AppState>) -> Result<(String, usize), String> {
    let picked = match path {
        Some(p) => Some(PathBuf::from(p)),
        None => tokio::task::spawn_blocking(|| {
            win_dialog::pick_file("导入 Modrinth 整合包 (.mrpack)", "Modrinth 整合包 (*.mrpack)|*.mrpack")
        })
        .await
        .map_err(|e| e.to_string())?,
    };
    let Some(mrpack_path) = picked else {
        return Err("已取消导入".into());
    };
    let (mc_dir, prefer_mcim, java_cfg) = {
        let g = state.cfg.lock().unwrap();
        (PathBuf::from(&g.game_path), g.prefer_mcim_mirror, g.java_path.clone())
    };
    let java_opt = if !java_cfg.trim().is_empty() && Path::new(&java_cfg).is_file() {
        Some(PathBuf::from(java_cfg))
    } else {
        let javas = java::detect_java_runtimes(&mc_dir);
        java::pick_best_java(&javas, 21)
    };
    let (pack_name, count) = mods::import_mrpack(&mrpack_path, &mc_dir, prefer_mcim, java_opt.as_deref()).await?;
    {
        let mut g = state.cfg.lock().unwrap();
        g.selected_version = pack_name.clone();
        state.save_if_allowed(&g);
    }
    Ok((pack_name, count))
}

// ── 5. DOWNLOAD / INSTANCES / LOADER / ACTIONS ───────────────────────────────

#[tauri::command]
pub async fn fetch_version_manifest(state: State<'_, AppState>) -> Result<Vec<ManifestVersion>, String> {
    let prefer_mirror = state.cfg.lock().unwrap().download_source != "official";
    mojang::fetch_version_manifest(prefer_mirror).await
}

#[tauri::command]
pub async fn fetch_loader_versions(
    mc_version: String,
    kind: String,
    state: State<'_, AppState>,
) -> Result<Vec<LoaderVersionItem>, String> {
    let use_bmcl = state.cfg.lock().unwrap().download_source != "official";
    match kind.to_ascii_lowercase().as_str() {
        "fabric" => loader::fetch_fabric_versions(&mc_version, use_bmcl).await,
        "forge" => loader::fetch_forge_versions(&mc_version).await,
        "neoforge" => loader::fetch_neoforge_versions(&mc_version).await,
        "quilt" => loader::fetch_quilt_versions(&mc_version).await,
        "optifine" => loader::fetch_optifine_versions(&mc_version).await,
        _ => Ok(Vec::new()),
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct InstallProgressPayload {
    pub id: String,
    pub stage: String,
    pub progress: u8,
}

#[tauri::command]
pub async fn install_instance_cmd(
    mv: ManifestVersion,
    kind: String,
    loader_version: String,
    custom_name: String,
    dl_id: Option<u32>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let (cancel, _cancel_guard) = state.dl_cancels.register(dl_id);
    let (mc_dir, use_bmcl, java_cfg) = {
        let g = state.cfg.lock().unwrap();
        (PathBuf::from(&g.game_path), g.download_source != "official", g.java_path.clone())
    };
    let lk = match kind.to_ascii_lowercase().as_str() {
        "fabric" => LoaderKind::Fabric,
        "forge" => LoaderKind::Forge,
        "neoforge" => LoaderKind::NeoForge,
        "quilt" => LoaderKind::Quilt,
        "optifine" => LoaderKind::OptiFine,
        _ => LoaderKind::Vanilla,
    };
    let req_java = minecraft::infer_java_from_mc(&mv.id);
    let java_path = if !java_cfg.trim().is_empty() && Path::new(&java_cfg).is_file() {
        PathBuf::from(java_cfg)
    } else {
        let javas = java::detect_java_runtimes(&mc_dir);
        java::pick_best_java(&javas, req_java).unwrap_or_default()
    };

    let _ = app.emit(
        "install-progress",
        InstallProgressPayload {
            id: mv.id.clone(),
            stage: format!("正在安装 Minecraft {} ({})…", mv.id, kind),
            progress: 12,
        },
    );

    let installed_id = match lk {
        LoaderKind::Vanilla => {
            let app_emit = app.clone();
            mojang::install_vanilla_version_streamed(
                &mv,
                &mc_dir,
                use_bmcl,
                &custom_name,
                Arc::clone(&cancel),
                move |prog| {
                    if let Some(id) = dl_id {
                        let _ = app_emit.emit(
                            "dl-progress",
                            DlProgressPayload {
                                dl_id: id,
                                downloaded_bytes: prog.downloaded_bytes,
                                total_bytes: prog.total_bytes,
                                speed_kbps: prog.speed_kbps,
                                stage: Some(prog.stage),
                                percent: Some(prog.percent),
                                auto_title: None,
                                auto_subtitle: None,
                            },
                        );
                    }
                },
            )
            .await?
        }
        other => {
            // Pre-install vanilla base with full progress + cancellation before running loader!
            let parent_json = mc_dir
                .join("versions")
                .join(&mv.id)
                .join(format!("{}.json", mv.id));
            if !parent_json.is_file() {
                let app_emit = app.clone();
                mojang::install_vanilla_version_streamed(
                    &mv,
                    &mc_dir,
                    use_bmcl,
                    "",
                    Arc::clone(&cancel),
                    move |prog| {
                        if let Some(id) = dl_id {
                            let _ = app_emit.emit(
                                "dl-progress",
                                DlProgressPayload {
                                    dl_id: id,
                                    downloaded_bytes: prog.downloaded_bytes,
                                    total_bytes: prog.total_bytes,
                                    speed_kbps: prog.speed_kbps,
                                    stage: Some(prog.stage),
                                    percent: Some((prog.percent * 0.78).min(78.0)),
                                    auto_title: None,
                                    auto_subtitle: None,
                                },
                            );
                        }
                    },
                )
                .await?;
            }
            cancel.check()?;
            if let Some(id) = dl_id {
                let _ = app.emit(
                    "dl-progress",
                    DlProgressPayload {
                        dl_id: id,
                        downloaded_bytes: 0,
                        total_bytes: 0,
                        speed_kbps: 0.0,
                        stage: Some(format!("正在写入 {} {} 加载器配置...", kind, loader_version)),
                        percent: Some(84.0),
                        auto_title: None,
                        auto_subtitle: None,
                    },
                );
            }
            match other {
                LoaderKind::Fabric => loader::install_fabric_instance(&mv, &loader_version, &custom_name, &mc_dir, use_bmcl).await?,
                LoaderKind::Quilt => loader::install_quilt_instance(&mv, &loader_version, &custom_name, &mc_dir, use_bmcl).await?,
                LoaderKind::Forge => loader::install_forge_instance(&mv, &loader_version, &custom_name, &mc_dir, &java_path, use_bmcl).await?,
                LoaderKind::NeoForge => loader::install_neoforge_instance(&mv, &loader_version, &custom_name, &mc_dir, &java_path, use_bmcl).await?,
                LoaderKind::OptiFine => loader::install_optifine_instance(&mv, &loader_version, &custom_name, &mc_dir, &java_path, use_bmcl).await?,
                LoaderKind::Vanilla => unreachable!(),
            }
        }
    };
    let _ = app.emit(
        "install-progress",
        InstallProgressPayload {
            id: installed_id.clone(),
            stage: "实例安装完成".into(),
            progress: 100,
        },
    );
    let updated_cfg = {
        let mut g = state.cfg.lock().unwrap();
        g.selected_version = installed_id.clone();
        state.save_if_allowed(&g);
        g.clone()
    };
    let _ = app.emit("config-updated", &updated_cfg);
    Ok(installed_id)
}

#[tauri::command]
pub fn clone_instance_cmd(src_id: String, new_id: String, state: State<'_, AppState>) -> Result<String, String> {
    let mc_dir = PathBuf::from(&state.cfg.lock().unwrap().game_path);
    mods::clone_instance(&mc_dir, &src_id, &new_id)
}

#[tauri::command]
pub fn delete_instance_cmd(instance_id: String, state: State<'_, AppState>) -> Result<(), String> {
    let mc_dir = PathBuf::from(&state.cfg.lock().unwrap().game_path);
    mods::delete_instance(&mc_dir, &instance_id)
}

#[tauri::command]
pub async fn create_desktop_shortcut_cmd(instance_id: String) -> Result<String, String> {
    tokio::task::spawn_blocking(move || win_dialog::create_desktop_shortcut(&instance_id))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn export_instance_mrpack_cmd(instance_id: String, mc_version: String, state: State<'_, AppState>) -> Result<usize, String> {
    let (inst_dir, mc_dir) = {
        let g = state.cfg.lock().unwrap();
        (resolve_game_dir(&g, &instance_id), PathBuf::from(&g.game_path))
    };
    let (loader_name, loader_ver) = minecraft::scan_local_instances(&mc_dir)
        .into_iter()
        .find(|i| i.id == instance_id)
        .map(|i| (i.loader, i.loader_version))
        .unwrap_or_default();
    let default_name = format!("{}.mrpack", instance_id);
    let out = tokio::task::spawn_blocking(move || {
        win_dialog::save_file("导出为 Modrinth 整合包", "Modrinth 整合包 (*.mrpack)|*.mrpack", &default_name)
    })
    .await
    .map_err(|e| e.to_string())?;
    let Some(out_path) = out else { return Ok(0); };
    parity_services::export_instance_mrpack(
        &inst_dir,
        &instance_id,
        &mc_version,
        &loader_name,
        &loader_ver,
        &out_path,
    )
}

// ── 6. VERSION SETTINGS (6 CONTENT SUB-TABS + MOD UPDATER + ADOPTIUM JRE) ────

#[derive(Debug, Clone, Serialize)]
pub struct ContentScanPayload {
    pub mods: Vec<ModJarInfo>,
    pub generic: Vec<GenericContentItem>,
}

#[tauri::command]
pub async fn scan_instance_content(
    instance_id: String,
    sub_tab: String,
    state: State<'_, AppState>,
) -> Result<ContentScanPayload, String> {
    let gdir = {
        let g = state.cfg.lock().unwrap();
        resolve_game_dir(&g, &instance_id)
    };
    tokio::task::spawn_blocking(move || {
        let sub = match sub_tab.to_ascii_lowercase().as_str() {
            "resourcepacks" => ContentSubTab::ResourcePacks,
            "shaderpacks" => ContentSubTab::ShaderPacks,
            "worlds" => ContentSubTab::Worlds,
            "screenshots" => ContentSubTab::Screenshots,
            "logs" => ContentSubTab::Logs,
            _ => ContentSubTab::Mods,
        };
        if sub == ContentSubTab::Mods {
            ContentScanPayload {
                mods: mods::scan_mods_dir(&gdir.join("mods")),
                generic: Vec::new(),
            }
        } else {
            ContentScanPayload {
                mods: Vec::new(),
                generic: mods::scan_generic_content(&gdir, sub),
            }
        }
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn toggle_content_file(path: String) -> Result<String, String> {
    mods::toggle_mod_enabled(Path::new(&path)).map(|p| p.to_string_lossy().to_string())
}

#[tauri::command]
pub fn delete_content_file(path: String) -> Result<(), String> {
    win_dialog::delete_to_recycle_bin(Path::new(&path))
}

#[tauri::command]
pub async fn check_and_update_mods_cmd(
    instance_id: String,
    mc_version: String,
    loader: String,
    state: State<'_, AppState>,
) -> Result<(usize, usize), String> {
    let (mods_dir, prefer_mcim) = {
        let g = state.cfg.lock().unwrap();
        (resolve_game_dir(&g, &instance_id).join("mods"), g.prefer_mcim_mirror)
    };
    parity_services::check_and_update_mods(&mods_dir, &mc_version, &loader, prefer_mcim).await
}

#[tauri::command]
pub async fn install_adoptium_java_cmd(
    major: u32,
    dl_id: Option<u32>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let (cancel, _cancel_guard) = state.dl_cancels.register(dl_id);
    let prefer_mirror = state.cfg.lock().unwrap().download_source != "official";
    let app_emit = app.clone();
    let path = parity_services::download_adoptium_java_streamed(major, prefer_mirror, cancel, move |prog| {
        if let Some(id) = dl_id {
            let _ = app_emit.emit(
                "dl-progress",
                DlProgressPayload {
                    dl_id: id,
                    downloaded_bytes: prog.downloaded_bytes,
                    total_bytes: prog.total_bytes,
                    speed_kbps: prog.speed_kbps,
                    stage: Some(prog.stage),
                    percent: Some(prog.percent),
                    auto_title: None,
                    auto_subtitle: None,
                },
            );
        }
    })
    .await?;
    java::invalidate_java_cache();
    let s = path.to_string_lossy().to_string();
    let updated_cfg = {
        let mut g = state.cfg.lock().unwrap();
        if g.java_path.trim().is_empty() {
            g.java_path = s.clone();
            state.save_if_allowed(&g);
        }
        g.clone()
    };
    let _ = app.emit("config-updated", &updated_cfg);
    Ok(s)
}

// ── 7. SKIN SELECTOR (THREE.JS WEBGL 3D + MOJANG UPLOAD + RECYCLE BIN) ───────

#[tauri::command]
pub async fn get_skins_cmd(state: State<'_, AppState>) -> Result<Vec<SkinDto>, String> {
    let username = state.cfg.lock().unwrap().username.clone();
    tokio::task::spawn_blocking(move || build_skin_dtos(&username))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn import_skin_cmd(path: Option<String>) -> Result<String, String> {
    let picked = match path {
        Some(p) => Some(PathBuf::from(p)),
        None => tokio::task::spawn_blocking(|| {
            win_dialog::pick_file("导入 Minecraft 皮肤 (.png)", "PNG 图片 (*.png)|*.png")
        })
        .await
        .map_err(|e| e.to_string())?,
    };
    let Some(src) = picked else { return Err("已取消选择".into()); };
    let dest = skin::import_skin_file(&src)?;
    Ok(dest.file_name().unwrap_or_default().to_string_lossy().to_string())
}

#[tauri::command]
pub async fn upload_skin_to_account_cmd(
    skin_name: String,
    slim: bool,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let mut acc = state.cfg.lock().unwrap().active_account();
    let username = acc.username.clone();
    let skins = skin::load_saved_skins(&username);
    let sk = skins
        .into_iter()
        .find(|s| s.name == skin_name)
        .ok_or_else(|| format!("未找到皮肤 {}", skin_name))?;
    let bytes = sk.png_bytes()?;
    if acc.kind == AccountKind::Microsoft {
        let now = chrono::Utc::now().timestamp();
        let needs_refresh =
            acc.access_token.is_empty() || acc.expiry_unix == 0 || now > acc.expiry_unix - 600;
        if needs_refresh && !acc.refresh_token.is_empty() {
            if let Ok(refreshed) = auth::refresh_microsoft_account(&acc).await {
                acc = refreshed.clone();
                let updated_cfg = {
                    let mut g = state.cfg.lock().unwrap();
                    g.upsert_account(refreshed);
                    state.save_if_allowed(&g);
                    g.clone()
                };
                let _ = app.emit("config-updated", &updated_cfg);
            }
        }
        let msg = parity_services::upload_skin_to_mojang(&acc.access_token, bytes.clone(), slim).await?;
        let _ = skin::save_account_skin_backup(&username, &bytes).await;
        Ok(msg)
    } else {
        let p = skin::save_account_skin_backup(&username, &bytes).await?;
        Ok(format!("已本地应用到当前账号（{}）", p.display()))
    }
}

#[tauri::command]
pub async fn sync_account_skin_cmd(state: State<'_, AppState>) -> Result<bool, String> {
    let acc = state.cfg.lock().unwrap().active_account();
    let (_, slim) = skin::fetch_account_skin(&acc).await?;
    {
        let mut g = state.cfg.lock().unwrap();
        g.skin_slim = slim;
        state.save_if_allowed(&g);
    }
    Ok(slim)
}

#[tauri::command]
pub fn delete_skin_cmd(path: String) -> Result<(), String> {
    skin::delete_skin_to_recycle_bin(Path::new(&path))
}

#[tauri::command]
pub fn edit_skin_external_cmd(path: String) {
    win_dialog::open_with_default_app(Path::new(&path));
}

// ── 8. LAB (8 TOOLS + 620-Q NCRE PYTHON EXAM ENGINE) ─────────────────────────

#[tauri::command]
pub fn analyze_crash_cmd(raw: String) -> CrashReportPayload {
    CrashReportPayload {
        diagnoses: crash::analyze_crash_log(&raw),
        key_exception: crash::extract_key_exception_line(&raw),
    }
}

#[tauri::command]
pub async fn read_text_file_dialog() -> Option<String> {
    tokio::task::spawn_blocking(|| {
        win_dialog::pick_file("选择崩溃报告或日志文件", "日志 (*.log;*.txt)|*.log;*.txt")
            .and_then(|p| std::fs::read(p).ok().map(|b| String::from_utf8_lossy(&b).into_owned()))
    })
    .await
    .ok()
    .flatten()
}

#[tauri::command]
pub fn offline_uuid_cmd(username: String) -> String {
    minecraft::offline_uuid(&username)
}

#[tauri::command]
pub async fn probe_ai_tools_cmd(check_updates: bool) -> Vec<AiToolInfo> {
    if check_updates {
        ai_tools::check_ai_tools_updates().await
    } else {
        ai_tools::probe_local_ai_tools()
    }
}

#[tauri::command]
pub fn launch_ai_tool_cmd(key: String) -> Result<String, String> {
    let tools = ai_tools::probe_local_ai_tools();
    let t = tools.iter().find(|x| x.key == key).ok_or("未找到该工具")?;
    ai_tools::launch_ai_tool(t)
}

#[tauri::command]
pub fn install_ai_tool_cmd(key: String) -> Result<String, String> {
    let tools = ai_tools::probe_local_ai_tools();
    let t = tools.iter().find(|x| x.key == key).ok_or("未找到该工具")?;
    ai_tools::install_or_update_ai_tool(t)
}

#[tauri::command]
pub fn create_ai_shortcuts_cmd() -> Result<usize, String> {
    let tools = ai_tools::probe_local_ai_tools();
    ai_tools::create_ai_tool_shortcuts(&tools)
}

#[tauri::command]
pub fn get_quiz_bank_cmd(state: State<'_, AppState>) -> serde_json::Value {
    let prog = state.quiz_progress.lock().unwrap().clone();
    serde_json::json!({
        "bank": &state.quiz_bank,
        "progress": prog,
    })
}

#[tauri::command]
pub fn record_quiz_choice_cmd(question_id: String, ok: bool, state: State<'_, AppState>) -> QuizProgress {
    let mut prog = state.quiz_progress.lock().unwrap();
    if let Some(q) = state.quiz_bank.choices.iter().find(|q| q.id == question_id) {
        prog.record_choice(q, ok);
        quiz::save_progress(&prog);
    }
    prog.clone()
}

#[tauri::command]
pub fn toggle_code_mastered_cmd(question_id: String, state: State<'_, AppState>) -> QuizProgress {
    let mut prog = state.quiz_progress.lock().unwrap();
    if !prog.mastered_code_ids.remove(&question_id) {
        prog.mastered_code_ids.insert(question_id);
    }
    quiz::save_progress(&prog);
    prog.clone()
}

#[tauri::command]
pub fn remove_wrong_id_cmd(question_id: String, state: State<'_, AppState>) -> QuizProgress {
    let mut prog = state.quiz_progress.lock().unwrap();
    prog.wrong_ids.retain(|x| x != &question_id);
    quiz::save_progress(&prog);
    prog.clone()
}

#[tauri::command]
pub fn clear_wrong_book_cmd(state: State<'_, AppState>) -> QuizProgress {
    let mut prog = state.quiz_progress.lock().unwrap();
    prog.wrong_ids.clear();
    quiz::save_progress(&prog);
    prog.clone()
}

#[tauri::command]
pub fn reset_quiz_progress_cmd(state: State<'_, AppState>) -> (QuizProgress, Option<String>) {
    let bak = quiz::reset_progress_with_backup().map(|p| p.to_string_lossy().to_string());
    let mut prog = state.quiz_progress.lock().unwrap();
    *prog = QuizProgress::default();
    (prog.clone(), bak)
}

#[tauri::command]
pub async fn run_python_code_cmd(code: String, stdin_text: String, expected_output: String) -> PythonRunResult {
    quiz::run_python_code(&code, &stdin_text, &expected_output).await
}

#[tauri::command]
pub fn generate_exam_paper_cmd(state: State<'_, AppState>) -> ExamPaper {
    ExamPaper::generate(&state.quiz_bank)
}

#[tauri::command]
pub fn submit_exam_paper_cmd(mut paper: ExamPaper, state: State<'_, AppState>) -> (ExamPaper, QuizProgress) {
    let mut prog = state.quiz_progress.lock().unwrap();
    paper.submit(&mut prog);
    quiz::save_progress(&prog);
    (paper, prog.clone())
}

// ── 9. GLOBAL FILE DROP HANDLER ──────────────────────────────────────────────

#[derive(Debug, Clone, Serialize)]
pub struct FileDropOutcome {
    pub kind: String,
    pub message: String,
}

fn classify_zip_dest_folder(path: &Path) -> &'static str {
    if let Ok(file) = std::fs::File::open(path) {
        if let Ok(mut zip) = zip::ZipArchive::new(file) {
            let mut has_pack_mcmeta = false;
            let mut has_shaders = false;
            for i in 0..zip.len().min(64) {
                if let Ok(entry) = zip.by_index(i) {
                    let n = entry.name().to_ascii_lowercase();
                    if n == "pack.mcmeta" || n.ends_with("/pack.mcmeta") {
                        has_pack_mcmeta = true;
                    }
                    if n.starts_with("shaders/") || n.contains("/shaders/") {
                        has_shaders = true;
                    }
                }
            }
            if has_shaders {
                return "shaderpacks";
            }
            if has_pack_mcmeta {
                return "resourcepacks";
            }
        }
    }
    "mods"
}

#[tauri::command]
pub async fn handle_file_drop_cmd(paths: Vec<String>, state: State<'_, AppState>) -> Result<FileDropOutcome, String> {
    if paths.is_empty() {
        return Err("没有接收到文件".into());
    }
    let mut last_kind = String::new();
    let mut summary: Vec<String> = Vec::new();
    for raw in &paths {
        let p = PathBuf::from(raw);
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        if ext == "png" {
            let dest = skin::import_skin_file(&p)?;
            last_kind = "skin".into();
            summary.push(format!("皮肤 {}", dest.file_name().unwrap_or_default().to_string_lossy()));
        } else if ext == "mrpack" {
            let (mc_dir, prefer_mcim, java_cfg) = {
                let g = state.cfg.lock().unwrap();
                (PathBuf::from(&g.game_path), g.prefer_mcim_mirror, g.java_path.clone())
            };
            let java_opt = if !java_cfg.trim().is_empty() && Path::new(&java_cfg).is_file() {
                Some(PathBuf::from(java_cfg))
            } else {
                let javas = java::detect_java_runtimes(&mc_dir);
                java::pick_best_java(&javas, 21)
            };
            let (pack, n) = mods::import_mrpack(&p, &mc_dir, prefer_mcim, java_opt.as_deref()).await?;
            {
                let mut g = state.cfg.lock().unwrap();
                g.selected_version = pack.clone();
                state.save_if_allowed(&g);
            }
            last_kind = "mrpack".into();
            summary.push(format!("整合包 {}（{} 个文件）", pack, n));
        } else if ext == "jar" || ext == "zip" {
            let sub = if ext == "zip" { classify_zip_dest_folder(&p) } else { "mods" };
            let dest_dir = {
                let g = state.cfg.lock().unwrap();
                resolve_game_dir(&g, &g.selected_version).join(sub)
            };
            std::fs::create_dir_all(&dest_dir).map_err(|e| e.to_string())?;
            let fname = p.file_name().and_then(|n| n.to_str()).unwrap_or("file.jar").to_string();
            std::fs::copy(&p, dest_dir.join(&fname)).map_err(|e| e.to_string())?;
            last_kind = "mod".into();
            summary.push(format!("{}/{}", sub, fname));
        }
    }
    if summary.is_empty() {
        return Err("不支持的文件格式（请拖入 .png / .mrpack / .jar / .zip）".into());
    }
    let msg = if summary.len() == 1 {
        format!("已导入：{}", summary[0])
    } else {
        format!("已批量导入 {} 个文件：{}", summary.len(), summary.iter().take(3).cloned().collect::<Vec<_>>().join("、"))
    };
    Ok(FileDropOutcome {
        kind: last_kind,
        message: msg,
    })
}

// ── 10. GPU WINDOW CAPTURE (FOR 1:1 VISUAL PARITY VERIFICATION) ──────────────

#[tauri::command]
pub fn capture_window_png_cmd(app: AppHandle, path: String) -> Result<String, String> {
    #[cfg(windows)]
    {
        let win = app.get_webview_window("main").ok_or("找不到主窗口")?;
        let hwnd = win.hwnd().map_err(|e| e.to_string())?.0 as isize;

        #[repr(C)]
        struct Rect { left: i32, top: i32, right: i32, bottom: i32 }
        #[repr(C)]
        struct BitmapInfoHeader {
            bi_size: u32,
            bi_width: i32,
            bi_height: i32,
            bi_planes: u16,
            bi_bit_count: u16,
            bi_compression: u32,
            bi_size_image: u32,
            bi_x_pels_per_meter: i32,
            bi_y_pels_per_meter: i32,
            bi_clr_used: u32,
            bi_clr_important: u32,
        }
        #[link(name = "user32")]
        extern "system" {
            fn GetWindowRect(hwnd: isize, rect: *mut Rect) -> i32;
            fn GetWindowDC(hwnd: isize) -> isize;
            fn ReleaseDC(hwnd: isize, hdc: isize) -> i32;
            fn PrintWindow(hwnd: isize, hdc_blt: isize, n_flags: u32) -> i32;
        }
        #[link(name = "gdi32")]
        extern "system" {
            fn CreateCompatibleDC(hdc: isize) -> isize;
            fn CreateCompatibleBitmap(hdc: isize, cx: i32, cy: i32) -> isize;
            fn SelectObject(hdc: isize, h: isize) -> isize;
            fn DeleteObject(ho: isize) -> i32;
            fn DeleteDC(hdc: isize) -> i32;
            fn GetDIBits(
                hdc: isize, hbm: isize, start: u32, c_lines: u32,
                lpv_bits: *mut u8, lpbmi: *mut BitmapInfoHeader, usage: u32,
            ) -> i32;
        }

        let mut rect = Rect { left: 0, top: 0, right: 0, bottom: 0 };
        unsafe {
            if GetWindowRect(hwnd, &mut rect) == 0 {
                return Err("GetWindowRect 失败".into());
            }
        }
        let w = (rect.right - rect.left).max(1) as u32;
        let h = (rect.bottom - rect.top).max(1) as u32;
        let mut bgra = vec![0u8; (w * h * 4) as usize];

        unsafe {
            let hdc_win = GetWindowDC(hwnd);
            let hdc_mem = CreateCompatibleDC(hdc_win);
            let hbm = CreateCompatibleBitmap(hdc_win, w as i32, h as i32);
            let old = SelectObject(hdc_mem, hbm);
            // PW_RENDERFULLCONTENT = 2 captures DirectComposition / WebView2 GPU frames!
            let _ = PrintWindow(hwnd, hdc_mem, 2);

            let mut bmi = BitmapInfoHeader {
                bi_size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                bi_width: w as i32,
                bi_height: -(h as i32), // top-down
                bi_planes: 1,
                bi_bit_count: 32,
                bi_compression: 0, // BI_RGB
                bi_size_image: 0,
                bi_x_pels_per_meter: 0,
                bi_y_pels_per_meter: 0,
                bi_clr_used: 0,
                bi_clr_important: 0,
            };
            let _ = GetDIBits(hdc_mem, hbm, 0, h, bgra.as_mut_ptr(), &mut bmi, 0);
            SelectObject(hdc_mem, old);
            DeleteObject(hbm);
            DeleteDC(hdc_mem);
            ReleaseDC(hwnd, hdc_win);
        }

        // Convert BGRA -> RGBA (opaque alpha for clean PNG screenshot)
        for px in bgra.chunks_exact_mut(4) {
            px.swap(0, 2);
            px[3] = 255;
        }

        let out = PathBuf::from(&path);
        if let Some(parent) = out.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let file = std::fs::File::create(&out).map_err(|e| e.to_string())?;
        PngEncoder::new(file)
            .write_image(&bgra, w, h, ColorType::Rgba8.into())
            .map_err(|e| e.to_string())?;

        let _ = win.close();
        return Ok(path);
    }
    #[cfg(not(windows))]
    {
        let _ = (app, path);
        Err("仅支持 Windows 截图".into())
    }
}

// ── 11. V1.3 POWER FEATURES: MOD AUDIT, DEPS, WORLDS/BACKUPS, SCREENSHOTS, SERVERS, NBT, UPDATER ──

#[tauri::command]
pub async fn audit_instance_mods_cmd(
    instance_id: String,
    loader: String,
    state: State<'_, AppState>,
) -> Result<ModAuditReport, String> {
    let gdir = {
        let g = state.cfg.lock().unwrap();
        resolve_game_dir(&g, &instance_id)
    };
    tokio::task::spawn_blocking(move || {
        let list = mods::scan_mods_dir(&gdir.join("mods"));
        mods::audit_mods(&list, &loader)
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn resolve_mod_deps_cmd(
    dep_refs: Vec<String>,
    instance_id: String,
    state: State<'_, AppState>,
) -> Result<Vec<ResolvedDependency>, String> {
    let (gdir, prefer_mcim, custom_api) = {
        let g = state.cfg.lock().unwrap();
        (
            resolve_game_dir(&g, &instance_id),
            g.prefer_mcim_mirror,
            g.modrinth_api_url.clone(),
        )
    };
    let installed_ids: Vec<String> = tokio::task::spawn_blocking(move || {
        mods::scan_mods_dir(&gdir.join("mods"))
            .into_iter()
            .filter(|m| !m.disabled)
            .flat_map(|m| {
                let mut ids = Vec::new();
                if !m.mod_id.is_empty() {
                    ids.push(m.mod_id);
                }
                ids.extend(m.provides);
                ids
            })
            .collect()
    })
    .await
    .unwrap_or_default();

    Ok(modrinth::resolve_modrinth_dependencies(
        &dep_refs,
        &installed_ids,
        prefer_mcim,
        &custom_api,
    )
    .await)
}

#[tauri::command]
pub async fn list_worlds_rich_cmd(
    instance_id: String,
    state: State<'_, AppState>,
) -> Result<Vec<RichWorldInfo>, String> {
    let gdir = {
        let g = state.cfg.lock().unwrap();
        resolve_game_dir(&g, &instance_id)
    };
    tokio::task::spawn_blocking(move || world_tools::list_worlds_rich(&gdir, &instance_id))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn list_world_backups_cmd(instance_id: String) -> Result<Vec<WorldBackupInfo>, String> {
    tokio::task::spawn_blocking(move || world_tools::list_world_backups(&instance_id))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn backup_world_cmd(
    instance_id: String,
    folder_name: String,
    state: State<'_, AppState>,
) -> Result<WorldBackupInfo, String> {
    let gdir = {
        let g = state.cfg.lock().unwrap();
        resolve_game_dir(&g, &instance_id)
    };
    tokio::task::spawn_blocking(move || world_tools::backup_world_zip(&gdir, &instance_id, &folder_name))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn restore_world_backup_cmd(
    instance_id: String,
    backup_path: String,
    world_name: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let gdir = {
        let g = state.cfg.lock().unwrap();
        resolve_game_dir(&g, &instance_id)
    };
    tokio::task::spawn_blocking(move || {
        world_tools::restore_world_backup(&gdir, Path::new(&backup_path), &world_name)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn list_screenshots_cmd(
    instance_id: String,
    state: State<'_, AppState>,
) -> Result<Vec<ScreenshotItem>, String> {
    let gdir = {
        let g = state.cfg.lock().unwrap();
        resolve_game_dir(&g, &instance_id)
    };
    tokio::task::spawn_blocking(move || world_tools::list_screenshots_gallery(&gdir))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn copy_screenshot_to_clipboard_cmd(path: String) -> Result<(), String> {
    tokio::task::spawn_blocking(move || world_tools::copy_image_to_clipboard(Path::new(&path)))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn read_image_full_data_url_cmd(path: String) -> Option<String> {
    file_to_image_data_url(Path::new(&path))
}

#[tauri::command]
pub async fn ping_servers_batch_cmd(addresses: Vec<String>) -> Vec<ServerStatus> {
    server_ping::ping_servers_batch(addresses).await
}

#[tauri::command]
pub async fn import_servers_dat_cmd(
    instance_id: String,
    state: State<'_, AppState>,
) -> Result<Vec<SavedServer>, String> {
    let (gdir, root_dir) = {
        let g = state.cfg.lock().unwrap();
        (resolve_game_dir(&g, &instance_id), PathBuf::from(&g.game_path))
    };
    tokio::task::spawn_blocking(move || {
        if gdir.join("servers.dat").is_file() {
            server_ping::import_servers_dat(&gdir)
        } else {
            server_ping::import_servers_dat(&root_dir)
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn inspect_nbt_file_cmd(path: String) -> Result<NbtInspectResult, String> {
    tokio::task::spawn_blocking(move || nbt::inspect_nbt_file(Path::new(&path)))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn download_and_apply_update_cmd(
    app: AppHandle,
    setup_url: String,
    sums_url: Option<String>,
    version_tag: String,
    silent: bool,
) -> Result<String, String> {
    let win = app
        .get_webview_window("main")
        .ok_or_else(|| "主窗口不可用".to_string())?;
    updater::download_and_launch_update(
        &win,
        &setup_url,
        sums_url.as_deref(),
        &version_tag,
        silent,
    )
    .await
}

// ── 12. V1.4 FLAGSHIP: MOD BISECT, GAME OPTIONS TUNING & EASYTIER P2P ────────

#[tauri::command]
pub fn bisect_status_cmd(instance_id: String, state: State<'_, AppState>) -> Option<BisectSession> {
    let gdir = {
        let g = state.cfg.lock().unwrap();
        resolve_game_dir(&g, &instance_id)
    };
    bisect::load_bisect_session(&gdir)
}

#[tauri::command]
pub async fn bisect_start_cmd(
    instance_id: String,
    state: State<'_, AppState>,
) -> Result<BisectSession, String> {
    let gdir = {
        let g = state.cfg.lock().unwrap();
        resolve_game_dir(&g, &instance_id)
    };
    tokio::task::spawn_blocking(move || bisect::start_bisect(&instance_id, &gdir))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn bisect_step_cmd(
    instance_id: String,
    crashed: bool,
    state: State<'_, AppState>,
) -> Result<BisectSession, String> {
    let gdir = {
        let g = state.cfg.lock().unwrap();
        resolve_game_dir(&g, &instance_id)
    };
    tokio::task::spawn_blocking(move || bisect::step_bisect(&gdir, crashed))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn bisect_abort_cmd(
    instance_id: String,
    state: State<'_, AppState>,
) -> Result<usize, String> {
    let gdir = {
        let g = state.cfg.lock().unwrap();
        resolve_game_dir(&g, &instance_id)
    };
    tokio::task::spawn_blocking(move || bisect::abort_and_restore_bisect(&gdir))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn bisect_finish_cmd(
    instance_id: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let gdir = {
        let g = state.cfg.lock().unwrap();
        resolve_game_dir(&g, &instance_id)
    };
    tokio::task::spawn_blocking(move || bisect::finish_bisect_keep_disabled(&gdir))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn load_game_options_cmd(
    instance_id: String,
    state: State<'_, AppState>,
) -> Result<GameOptionsDto, String> {
    let gdir = {
        let g = state.cfg.lock().unwrap();
        resolve_game_dir(&g, &instance_id)
    };
    tokio::task::spawn_blocking(move || game_options::load_game_options(&gdir))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn save_game_options_cmd(
    instance_id: String,
    options: GameOptionsDto,
    write_sodium: bool,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let gdir = {
        let g = state.cfg.lock().unwrap();
        resolve_game_dir(&g, &instance_id)
    };
    tokio::task::spawn_blocking(move || game_options::save_game_options(&gdir, &options, write_sodium))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn p2p_status_cmd(
    query_peers: bool,
    state: State<'_, AppState>,
) -> Result<P2pStatusDto, String> {
    let p2p_arc = Arc::clone(&state.p2p);
    tokio::task::spawn_blocking(move || {
        let mut dto = {
            let mut g = p2p_arc.lock().unwrap();
            p2p::build_status_snapshot(&mut g)
        };
        // Query peers strictly outside the P2P runtime mutex so stop/exit never deadlocks.
        if dto.running && query_peers {
            dto.peers = p2p::query_easytier_peers();
        }
        dto
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn p2p_download_core_cmd(
    dl_id: Option<u32>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let (cancel, _cancel_guard) = state.dl_cancels.register(dl_id);
    let prefer_mirror = state.cfg.lock().unwrap().download_source != "official";
    let win = app.get_webview_window("main");
    let app_emit = app.clone();
    p2p::download_easytier_core_streamed(win.as_ref(), prefer_mirror, cancel, move |prog| {
        if let Some(id) = dl_id {
            let _ = app_emit.emit(
                "dl-progress",
                DlProgressPayload {
                    dl_id: id,
                    downloaded_bytes: prog.downloaded_bytes,
                    total_bytes: prog.total_bytes,
                    speed_kbps: prog.speed_kbps,
                    stage: Some(prog.stage),
                    percent: Some(prog.percent),
                    auto_title: None,
                    auto_subtitle: None,
                },
            );
        }
    })
    .await
}

#[tauri::command]
pub async fn p2p_scan_lan_cmd() -> Result<Vec<DetectedLanWorld>, String> {
    tokio::task::spawn_blocking(|| p2p::scan_minecraft_lan_worlds(2200))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn p2p_start_host_cmd(
    host_port: u16,
    relay_url: String,
    backup_relay_url: Option<String>,
    state: State<'_, AppState>,
) -> Result<P2pStatusDto, String> {
    let p2p_arc = Arc::clone(&state.p2p);
    let backup = backup_relay_url.unwrap_or_default();
    tokio::task::spawn_blocking(move || {
        let mut g = p2p_arc.lock().unwrap();
        p2p::start_host_room(&mut g, host_port, &relay_url, &backup)?;
        Ok(p2p::build_status_dto(&mut g, false))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn p2p_benchmark_relays_cmd() -> Vec<RelayNodeProbe> {
    p2p::benchmark_public_relays().await
}

#[tauri::command]
pub fn p2p_preview_invite_cmd(invite_code: String) -> InvitePreviewDto {
    p2p::preview_invite_code(&invite_code)
}

#[tauri::command]
pub async fn p2p_start_guest_cmd(
    invite_code: String,
    local_port: u16,
    state: State<'_, AppState>,
) -> Result<P2pStatusDto, String> {
    let p2p_arc = Arc::clone(&state.p2p);
    tokio::task::spawn_blocking(move || {
        let mut g = p2p_arc.lock().unwrap();
        p2p::start_guest_room(&mut g, &invite_code, local_port)?;
        Ok(p2p::build_status_dto(&mut g, false))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn p2p_stop_cmd(state: State<'_, AppState>) -> Result<P2pStatusDto, String> {
    let p2p_arc = Arc::clone(&state.p2p);
    tokio::task::spawn_blocking(move || {
        let mut g = p2p_arc.lock().unwrap();
        g.stop();
        p2p::build_status_dto(&mut g, false)
    })
    .await
    .map_err(|e| e.to_string())
}

// ── 13. V1.5 INNOVATIONS: LIVE KILL, TELEMETRY HEATMAP, FPS DOCTOR, PACKS, CONFIG EDITOR, INSTANCE DIFF, BAT EXPORT ──

#[tauri::command]
pub async fn kill_live_process_cmd(state: State<'_, AppState>) -> Result<(), String> {
    let pid = {
        let mut lp = state.live_pid.lock().unwrap();
        let taken = lp.take();
        *state.live_process.lock().unwrap() = None;
        taken
    };
    let Some(pid) = pid else {
        return Ok(());
    };
    state.killed_pids.lock().unwrap().insert(pid);
    tokio::task::spawn_blocking(move || -> Result<(), String> {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            let _ = std::process::Command::new("taskkill.exe")
                .args(["/PID", &pid.to_string(), "/T", "/F"])
                .creation_flags(0x08000000)
                .status();
        }
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn get_telemetry_report_cmd(state: State<'_, AppState>) -> Result<TelemetryReport, String> {
    let (cfg_snap, quiz_attempted) = {
        let g = state.cfg.lock().unwrap().clone();
        let qp = state.quiz_progress.lock().unwrap();
        (g, qp.attempted)
    };
    tokio::task::spawn_blocking(move || {
        let instances = minecraft::scan_local_instances(Path::new(&cfg_snap.game_path));
        telemetry::build_telemetry_report(&cfg_snap, &instances, quiz_attempted as usize)
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn run_fps_doctor_cmd(
    instance_id: String,
    state: State<'_, AppState>,
) -> Result<FpsDoctorReport, String> {
    let cfg_snap = state.cfg.lock().unwrap().clone();
    tokio::task::spawn_blocking(move || {
        let mc_dir = PathBuf::from(&cfg_snap.game_path);
        let instances = minecraft::scan_local_instances(&mc_dir);
        let inst = instances
            .iter()
            .find(|i| !i.is_broken && i.id == instance_id)
            .or_else(|| instances.iter().find(|i| !i.is_broken))
            .cloned()
            .ok_or_else(|| "暂无有效本地游戏实例可体检".to_string())?;
        let javas = java::detect_java_runtimes(&mc_dir);
        let gdir = resolve_game_dir(&cfg_snap, &inst.id);
        Ok(fps_doctor::run_fps_doctor(&cfg_snap, &inst, &gdir, &javas))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[derive(Debug, Clone, Serialize)]
pub struct BatchProgressPayload {
    pub done: usize,
    pub total: usize,
    pub ok: usize,
    pub current: String,
}

#[tauri::command]
pub async fn install_opt_mods_batch_cmd(
    instance_id: String,
    project_ids: Vec<String>,
    kind: Option<String>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(usize, usize), String> {
    let pk = share_code::parse_project_kind(kind.as_deref().unwrap_or("mod"));
    let (gdir, mc_ver, loader_name, prefer_mcim, custom_api) = {
        let g = state.cfg.lock().unwrap();
        let mc_dir = PathBuf::from(&g.game_path);
        let inst = minecraft::scan_local_instances(&mc_dir)
            .into_iter()
            .find(|i| !i.is_broken && i.id == instance_id)
            .ok_or_else(|| format!("未找到实例 {}", instance_id))?;
        (
            resolve_game_dir(&g, &inst.id),
            inst.mc_version,
            inst.loader.to_ascii_lowercase(),
            g.prefer_mcim_mirror,
            g.modrinth_api_url.clone(),
        )
    };
    let total = project_ids.len();
    let sem = Arc::new(tokio::sync::Semaphore::new(4));
    let mut set = tokio::task::JoinSet::new();
    for pid in project_ids {
        let permit = Arc::clone(&sem);
        let gd = gdir.clone();
        let mv = mc_ver.clone();
        let ld = loader_name.clone();
        let capi = custom_api.clone();
        set.spawn(async move {
            let _p = permit.acquire_owned().await.ok();
            let res = modrinth::install_latest_file(&pid, pk, &gd, prefer_mcim, &capi, &mv, &ld).await;
            (pid, res.is_ok())
        });
    }
    let mut done = 0usize;
    let mut ok = 0usize;
    while let Some(joined) = set.join_next().await {
        done += 1;
        let current = match joined {
            Ok((pid, success)) => {
                if success { ok += 1; }
                pid
            }
            Err(_) => String::new(),
        };
        let _ = app.emit("batch-progress", BatchProgressPayload { done, total, ok, current });
    }
    Ok((ok, total))
}

#[tauri::command]
pub async fn list_resource_packs_rich_cmd(
    instance_id: String,
    state: State<'_, AppState>,
) -> Result<Vec<RichResourcePack>, String> {
    let gdir = {
        let g = state.cfg.lock().unwrap();
        resolve_game_dir(&g, &instance_id)
    };
    tokio::task::spawn_blocking(move || world_tools::list_resource_packs_rich(&gdir))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn list_config_files_cmd(
    instance_id: String,
    state: State<'_, AppState>,
) -> Result<Vec<ConfigFileEntry>, String> {
    let gdir = {
        let g = state.cfg.lock().unwrap();
        resolve_game_dir(&g, &instance_id)
    };
    tokio::task::spawn_blocking(move || world_tools::list_config_files(&gdir))
        .await
        .map_err(|e| e.to_string())
}

fn verify_path_inside_config_dir(gdir: &Path, target: &Path) -> Result<PathBuf, String> {
    let cfg_dir = gdir.join("config");
    let canon_root = std::fs::canonicalize(&cfg_dir)
        .map_err(|_| "当前实例不存在 config 目录".to_string())?;
    let canon_target = std::fs::canonicalize(target)
        .map_err(|e| format!("无法访问目标配置文件: {}", e))?;
    if !canon_target.starts_with(&canon_root) {
        return Err("拒绝访问非当前实例 config 目录下的文件".into());
    }
    Ok(canon_target)
}

#[tauri::command]
pub async fn read_config_file_cmd(
    instance_id: String,
    path: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let gdir = {
        let g = state.cfg.lock().unwrap();
        resolve_game_dir(&g, &instance_id)
    };
    tokio::task::spawn_blocking(move || {
        let safe_path = verify_path_inside_config_dir(&gdir, Path::new(&path))?;
        world_tools::read_config_file(&safe_path)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn save_config_file_cmd(
    instance_id: String,
    path: String,
    content: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let gdir = {
        let g = state.cfg.lock().unwrap();
        resolve_game_dir(&g, &instance_id)
    };
    tokio::task::spawn_blocking(move || {
        let safe_path = verify_path_inside_config_dir(&gdir, Path::new(&path))?;
        world_tools::save_config_file(&safe_path, &content)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn diff_instances_cmd(
    left_id: String,
    right_id: String,
    state: State<'_, AppState>,
) -> Result<InstanceDiffReport, String> {
    let (ldir, rdir) = {
        let g = state.cfg.lock().unwrap();
        (resolve_game_dir(&g, &left_id), resolve_game_dir(&g, &right_id))
    };
    tokio::task::spawn_blocking(move || {
        world_tools::diff_two_instances(&left_id, &ldir, &right_id, &rdir)
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn copy_mod_to_instance_cmd(
    src_path: String,
    dst_instance_id: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let dst_dir = {
        let g = state.cfg.lock().unwrap();
        resolve_game_dir(&g, &dst_instance_id)
    };
    tokio::task::spawn_blocking(move || {
        world_tools::copy_mod_to_instance(Path::new(&src_path), &dst_dir)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn export_launch_bat_cmd(
    instance_id: String,
    state: State<'_, AppState>,
) -> Result<Option<String>, String> {
    let out_opt = tokio::task::spawn_blocking({
        let def = format!("launch_{}.bat", instance_id);
        move || win_dialog::save_file("导出独立启动脚本 (.bat)", "Windows 批处理 (*.bat)|*.bat", &def)
    })
    .await
    .map_err(|e| e.to_string())?;
    let Some(out_path) = out_opt else {
        return Ok(None);
    };
    let cfg = state.cfg.lock().unwrap().clone();
    let mc_dir = PathBuf::from(&cfg.game_path);
    let javas = java::detect_java_runtimes(&mc_dir);
    let instances = minecraft::scan_local_instances(&mc_dir);
    let inst = instances
        .iter()
        .find(|i| !i.is_broken && i.id == instance_id)
        .cloned()
        .ok_or_else(|| format!("未找到实例 {}", instance_id))?;
    if !world_tools::is_safe_single_segment(&inst.id)
        || inst.id.contains(['\r', '\n', '"'])
    {
        return Err("实例名包含不安全字符，无法安全生成批处理脚本".into());
    }
    let prof = config::load_instance_profile(&inst.version_dir);
    let java_exe = if prof.custom_java && !prof.java_path.trim().is_empty() {
        prof.java_path
    } else if !cfg.java_path.trim().is_empty() {
        cfg.java_path.clone()
    } else {
        java::pick_best_java(&javas, inst.required_java)
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| "javaw.exe".into())
    };
    let gdir = resolve_game_dir(&cfg, &inst.id);
    let self_exe = std::env::current_exe()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| "tsuru-launcher.exe".into());
    let safe_id_echo = escape_cmd_echo(&inst.id);
    let safe_loader = inst.loader.replace(['\r', '\n'], " ");
    let safe_mc = inst.mc_version.replace(['\r', '\n'], " ");
    let safe_gdir = gdir.display().to_string().replace(['\r', '\n'], " ");
    let safe_java = java_exe.replace(['\r', '\n'], " ");
    let safe_exe = self_exe.replace(['\r', '\n', '"'], "");
    let script = format!(
        "@echo off\r\nchcp 65001 >nul\r\nREM Tsuru Launcher 独立启动脚本 — 实例：{id_rem} ({loader} {mc})\r\nREM 游戏目录：{gdir}\r\nREM Java 运行时：{java}\r\necho 正在通过 Tsuru Launcher 启动 {id_echo} ...\r\nstart \"\" \"{exe}\" --launch \"{id_arg}\"\r\n",
        id_rem = inst.id.replace(['\r', '\n'], " "),
        loader = safe_loader,
        mc = safe_mc,
        gdir = safe_gdir,
        java = safe_java,
        id_echo = safe_id_echo,
        exe = safe_exe,
        id_arg = inst.id,
    );
    std::fs::write(&out_path, script).map_err(|e| e.to_string())?;
    Ok(Some(out_path.to_string_lossy().to_string()))
}

// ── 14. V1.6 PACK: STORAGE LENS, AI CRASH PROMPT, INTERACTIVE MOD UPDATE PREVIEW ──

#[tauri::command]
pub async fn analyze_storage_cmd(state: State<'_, AppState>) -> Result<StorageReport, String> {
    let mc_dir = PathBuf::from(&state.cfg.lock().unwrap().game_path);
    let appdata = config::tsuru_appdata_dir();
    let cache = config::tsuru_local_cache_dir();
    tokio::task::spawn_blocking(move || storage::analyze_storage(&mc_dir, &appdata, &cache))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn clean_old_logs_cmd(state: State<'_, AppState>) -> Result<(u64, usize), String> {
    let mc_dir = PathBuf::from(&state.cfg.lock().unwrap().game_path);
    tokio::task::spawn_blocking(move || storage::clean_old_logs_and_crashes(&mc_dir))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn load_latest_crash_cmd(
    instance_id: String,
    state: State<'_, AppState>,
) -> Result<LatestCrashFile, String> {
    let gdir = {
        let g = state.cfg.lock().unwrap();
        resolve_game_dir(&g, &instance_id)
    };
    tokio::task::spawn_blocking(move || crash::load_latest_crash_report(&gdir))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn build_ai_crash_prompt_cmd(
    raw: String,
    instance_id: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let cfg = state.cfg.lock().unwrap().clone();
    tokio::task::spawn_blocking(move || {
        let mc_dir = PathBuf::from(&cfg.game_path);
        let instances = minecraft::scan_local_instances(&mc_dir);
        let inst = instances
            .iter()
            .find(|i| !i.is_broken && i.id == instance_id)
            .or_else(|| instances.iter().find(|i| !i.is_broken));
        let (inst_name, mc_ver, loader_name, gdir, ram_mb, java_str) = if let Some(i) = inst {
            let prof = config::load_instance_profile(&i.version_dir);
            let ram = effective_alloc_ram_mb(&cfg, &prof);
            let javas = java::detect_java_runtimes(&mc_dir);
            let jtxt = java::pick_best_java(&javas, i.required_java)
                .and_then(|p| javas.iter().find(|j| j.path == p).map(|j| format!("Java {} ({})", j.major, j.vendor)))
                .unwrap_or_else(|| format!("要求 Java {}+", i.required_java));
            (i.id.clone(), i.mc_version.clone(), i.loader.clone(), resolve_game_dir(&cfg, &i.id), ram, jtxt)
        } else {
            ("未知实例".into(), "未知".into(), "未知".into(), mc_dir.clone(), cfg.max_ram_mb, "未知".into())
        };
        let enabled_mods: Vec<String> = mods::scan_mods_dir(&gdir.join("mods"))
            .into_iter()
            .filter(|m| !m.disabled)
            .map(|m| if m.version.is_empty() { m.display_name } else { format!("{} ({})", m.display_name, m.version) })
            .collect();
        let gpu = fps_doctor::detect_windows_gpu();
        crash::build_ai_crash_prompt(&raw, &inst_name, &mc_ver, &loader_name, &java_str, ram_mb, &gpu, &enabled_mods)
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn preview_mod_updates_cmd(
    instance_id: String,
    mc_version: String,
    loader: String,
    state: State<'_, AppState>,
) -> Result<ModUpdatePreviewReport, String> {
    let (mods_dir, prefer_mcim) = {
        let g = state.cfg.lock().unwrap();
        (resolve_game_dir(&g, &instance_id).join("mods"), g.prefer_mcim_mirror)
    };
    parity_services::preview_mod_updates(&mods_dir, &mc_version, &loader, prefer_mcim).await
}

#[tauri::command]
pub async fn apply_selected_mod_updates_cmd(
    instance_id: String,
    items: Vec<ModUpdateCandidate>,
    state: State<'_, AppState>,
) -> Result<(usize, usize), String> {
    let (mods_dir, prefer_mcim) = {
        let g = state.cfg.lock().unwrap();
        (resolve_game_dir(&g, &instance_id).join("mods"), g.prefer_mcim_mirror)
    };
    parity_services::apply_selected_mod_updates(&mods_dir, items, prefer_mcim).await
}

// ── 15. V1.7 PACK: INSTANCE SHARE CODES, STARTER RECIPES, SKIN BY USERNAME ───

#[tauri::command]
pub async fn export_instance_share_code_cmd(
    instance_id: String,
    state: State<'_, AppState>,
) -> Result<ShareExportResult, String> {
    let (mc_ver, loader, ram_mb, mods_dir, prefer_mcim) = {
        let g = state.cfg.lock().unwrap();
        let mc_dir = PathBuf::from(&g.game_path);
        let inst = minecraft::scan_local_instances(&mc_dir)
            .into_iter()
            .find(|i| !i.is_broken && i.id == instance_id)
            .ok_or_else(|| format!("未找到有效实例 {}", instance_id))?;
        let prof = config::load_instance_profile(&inst.version_dir);
        let ram = effective_alloc_ram_mb(&g, &prof);
        (
            inst.mc_version,
            inst.loader,
            ram,
            resolve_game_dir(&g, &inst.id).join("mods"),
            g.prefer_mcim_mirror,
        )
    };
    share_code::export_instance_share_code(&instance_id, &mc_ver, &loader, ram_mb, &mods_dir, prefer_mcim).await
}

#[tauri::command]
pub fn preview_instance_share_code_cmd(code: String) -> ShareCodePreview {
    share_code::preview_share_code(&code)
}

#[tauri::command]
pub async fn apply_instance_share_code_cmd(
    instance_id: String,
    entries: Vec<ShareModEntry>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(usize, usize), String> {
    let (gdir, mc_ver, loader_name, prefer_mcim, custom_api) = {
        let g = state.cfg.lock().unwrap();
        let mc_dir = PathBuf::from(&g.game_path);
        let inst = minecraft::scan_local_instances(&mc_dir)
            .into_iter()
            .find(|i| !i.is_broken && i.id == instance_id)
            .ok_or_else(|| format!("未找到目标实例 {}", instance_id))?;
        (
            resolve_game_dir(&g, &inst.id),
            inst.mc_version,
            inst.loader.to_ascii_lowercase(),
            g.prefer_mcim_mirror,
            g.modrinth_api_url.clone(),
        )
    };
    let total = entries.len();
    let sem = Arc::new(tokio::sync::Semaphore::new(4));
    let mut set = tokio::task::JoinSet::new();
    for entry in entries {
        let permit = Arc::clone(&sem);
        let gd = gdir.clone();
        let mv = mc_ver.clone();
        let ld = loader_name.clone();
        let capi = custom_api.clone();
        set.spawn(async move {
            let _p = permit.acquire_owned().await.ok();
            let pk = share_code::parse_project_kind(&entry.kind);
            // Try exact pinned version first if provided, fallback to latest compatible project_id
            let exact_ok = if !entry.vid.trim().is_empty() {
                let vref = format!("ver:{}", entry.vid.trim());
                modrinth::install_latest_file(&vref, pk, &gd, prefer_mcim, &capi, &mv, &ld)
                    .await
                    .is_ok()
            } else {
                false
            };
            let ok = if exact_ok {
                true
            } else {
                modrinth::install_latest_file(&entry.pid, pk, &gd, prefer_mcim, &capi, &mv, &ld)
                    .await
                    .is_ok()
            };
            (entry.name, ok)
        });
    }
    let mut done = 0usize;
    let mut ok = 0usize;
    while let Some(joined) = set.join_next().await {
        done += 1;
        let current = match joined {
            Ok((name, success)) => {
                if success { ok += 1; }
                name
            }
            Err(_) => String::new(),
        };
        let _ = app.emit("batch-progress", BatchProgressPayload { done, total, ok, current });
    }
    Ok((ok, total))
}

#[tauri::command]
pub async fn list_starter_recipes_cmd(
    instance_id: String,
    state: State<'_, AppState>,
) -> Result<Vec<StarterRecipeBundle>, String> {
    let cfg = state.cfg.lock().unwrap().clone();
    tokio::task::spawn_blocking(move || {
        let mc_dir = PathBuf::from(&cfg.game_path);
        let instances = minecraft::scan_local_instances(&mc_dir);
        let inst = instances
            .iter()
            .find(|i| !i.is_broken && i.id == instance_id)
            .or_else(|| instances.iter().find(|i| !i.is_broken));
        let (loader, gdir) = if let Some(i) = inst {
            (i.loader.clone(), resolve_game_dir(&cfg, &i.id))
        } else {
            ("Vanilla".into(), mc_dir)
        };
        share_code::list_starter_recipes(&loader, &gdir)
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn fetch_skin_by_username_cmd(username: String) -> Result<(String, bool), String> {
    skin::fetch_skin_by_username(&username).await
}

#[tauri::command]
pub async fn save_skin_render_png_cmd(
    data_url: String,
    default_name: String,
) -> Result<Option<String>, String> {
    let b64 = data_url
        .split_once("base64,")
        .map(|(_, r)| r)
        .ok_or_else(|| "无效的 3D 渲染 PNG 数据".to_string())?;
    let bytes = B64.decode(b64).map_err(|e| format!("PNG 解码失败: {}", e))?;
    let safe_def = format!("{}_3d_render.png", default_name.replace(['\\', '/', ':', '*', '?', '"', '<', '>', '|'], "_"));
    let out_opt = tokio::task::spawn_blocking(move || {
        win_dialog::save_file("导出 3D 透明皮肤立绘 PNG", "PNG 图片 (*.png)|*.png", &safe_def)
    })
    .await
    .map_err(|e| e.to_string())?;
    let Some(out_path) = out_opt else {
        return Ok(None);
    };
    std::fs::write(&out_path, &bytes).map_err(|e| format!("保存 PNG 失败: {}", e))?;
    Ok(Some(out_path.to_string_lossy().to_string()))
}

// ── 16. V1.9 PACK: EXTERNAL LAUNCHER IMPORTER & PRE-LAUNCH FLIGHT CHECK ──────

#[derive(Debug, Clone, Serialize)]
pub struct FlightIssue {
    pub severity: String, // "critical" | "warn"
    pub title: String,
    pub detail: String,
    pub fix_action: Option<String>,
    pub fix_label: Option<String>,
    pub fix_payload: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FlightCheckReport {
    pub instance_id: String,
    pub can_launch_clean: bool,
    pub issues: Vec<FlightIssue>,
}

#[tauri::command]
pub async fn pre_launch_flight_check_cmd(
    instance_id: String,
    state: State<'_, AppState>,
) -> Result<FlightCheckReport, String> {
    let cfg = state.cfg.lock().unwrap().clone();
    tokio::task::spawn_blocking(move || {
        let mut issues = Vec::new();
        if cfg.accounts.is_empty() {
            issues.push(FlightIssue {
                severity: "critical".into(),
                title: "尚未登录任何游戏账号".into(),
                detail: "请先添加微软正版、第三方外置或离线账号再启动。".into(),
                fix_action: Some("flight-open-login".into()),
                fix_label: Some("去添加账号".into()),
                fix_payload: None,
            });
        }
        let mc_dir = PathBuf::from(&cfg.game_path);
        let instances = minecraft::scan_local_instances(&mc_dir);
        let Some(inst) = instances.iter().find(|i| !i.is_broken && i.id == instance_id) else {
            issues.push(FlightIssue {
                severity: "critical".into(),
                title: format!("实例「{}」配置损坏或不存在", instance_id),
                detail: "未在本地版本目录找到有效的版本 JSON 文件，请刷新实例库或重新安装该版本。".into(),
                fix_action: None,
                fix_label: None,
                fix_payload: None,
            });
            return FlightCheckReport {
                instance_id,
                can_launch_clean: false,
                issues,
            };
        };
        let prof = config::load_instance_profile(&inst.version_dir);
        let javas = java::detect_java_runtimes(&mc_dir);
        if !prof.ignore_java_warning {
            if let Err(err_detail) = resolve_instance_java(&cfg, &prof, inst.required_java, &javas) {
                issues.push(FlightIssue {
                    severity: "critical".into(),
                    title: format!("缺少兼容的 Java {} 运行时", inst.required_java),
                    detail: err_detail,
                    fix_action: Some("flight-install-java".into()),
                    fix_label: Some(format!("一键装 JRE {}", inst.required_java)),
                    fix_payload: Some(inst.required_java.to_string()),
                });
            }
        }
        let gdir = resolve_game_dir(&cfg, &inst.id);
        let mod_list = mods::scan_mods_dir(&gdir.join("mods"));
        let audit = mods::audit_mods(&mod_list, &inst.loader);
        for issue in audit.issues.into_iter().filter(|x| x.severity == "error").take(4) {
            issues.push(FlightIssue {
                severity: "critical".into(),
                title: issue.title,
                detail: issue.detail,
                fix_action: issue.action_path.as_ref().map(|_| "flight-disable-mod".into()),
                fix_label: issue.action_path.as_ref().map(|_| "一键禁用冲突 Mod".into()),
                fix_payload: issue.action_path,
            });
        }
        let mut sys = System::new();
        sys.refresh_memory();
        let avail_mb = (sys.available_memory() / (1024 * 1024)) as u32;
        let alloc_mb = effective_alloc_ram_mb(&cfg, &prof);
        if avail_mb > 0 && alloc_mb > avail_mb.saturating_add(1536) {
            issues.push(FlightIssue {
                severity: "warn".into(),
                title: format!("分配内存 ({} MB) 高于当前可用空闲内存 ({} MB)", alloc_mb, avail_mb),
                detail: "继续启动可能导致系统频繁写入虚拟内存卡顿，建议先关闭多余浏览器标签或下调内存。".into(),
                fix_action: None,
                fix_label: None,
                fix_payload: None,
            });
        }
        let has_critical = issues.iter().any(|i| i.severity == "critical");
        FlightCheckReport {
            instance_id: inst.id.clone(),
            can_launch_clean: !has_critical,
            issues,
        }
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn discover_external_profiles_cmd() -> Result<Vec<ExternalProfile>, String> {
    tokio::task::spawn_blocking(importer::discover_external_profiles)
        .await
        .map_err(|e| e.to_string())
}

#[allow(clippy::too_many_arguments)]
#[tauri::command]
pub async fn import_external_profile_cmd(
    src_game_dir: String,
    dst_instance_id: String,
    include_mods: bool,
    include_worlds: bool,
    include_packs: bool,
    include_configs: bool,
    state: State<'_, AppState>,
) -> Result<ImportSummary, String> {
    let dst_dir = {
        let g = state.cfg.lock().unwrap();
        resolve_game_dir(&g, &dst_instance_id)
    };
    tokio::task::spawn_blocking(move || {
        importer::import_from_external_dir(
            Path::new(&src_game_dir),
            &dst_dir,
            include_mods,
            include_worlds,
            include_packs,
            include_configs,
        )
    })
    .await
    .map_err(|e| e.to_string())?
}
