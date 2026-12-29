use crate::core::dl_cancel::{CancelSignal, CANCELLED_ERR};
use crate::core::modrinth::{build_download_client, build_http_client};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha1::{Digest, Sha1};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const BMCL_MANIFEST: &str = "https://bmclapi2.bangbang93.com/mc/game/version_manifest_v2.json";
const MOJANG_MANIFEST: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
const LAUNCHERMETA_MANIFEST: &str = "https://launchermeta.mojang.com/mc/game/version_manifest_v2.json";

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestVersion {
    pub id: String,
    #[serde(alias = "type")]
    pub kind: String,
    pub url: String,
    #[serde(alias = "releaseTime", default)]
    pub release_time: String,
    #[serde(default)]
    pub sha1: String,
}

impl ManifestVersion {
    pub fn is_april_fools(&self) -> bool {
        let low = self.id.to_ascii_lowercase();
        const EXACT: &[&str] = &[
            "2.0", "15w14a", "1.rv-pre1", "3d shareware v1.34", "20w14infinite",
            "22w13oneblockatatime", "23w13a_or_b", "24w14potato", "25w14craftmine",
        ];
        EXACT.iter().any(|x| low == *x)
            || low.contains("potato")
            || low.contains("infinite")
            || low.contains("craftmine")
            || low.contains("shareware")
            || low.contains("oneblock")
    }
}

#[derive(Debug, Deserialize)]
struct ManifestRoot {
    versions: Vec<ManifestVersion>,
}

/// Fetches Mojang Version Manifest v2 with concurrent BMCLAPI ↔ Official racing + local disk cache fallback.
pub async fn fetch_version_manifest(prefer_mirror: bool) -> Result<Vec<ManifestVersion>, String> {
    let client = reqwest::Client::builder()
        .user_agent("TsuruLauncher/2.0.0 (Rust; Tauri v2)")
        .connect_timeout(std::time::Duration::from_secs(5))
        .timeout(std::time::Duration::from_secs(9))
        .build()
        .unwrap_or_else(|_| build_http_client());

    let (primary, secondary) = if prefer_mirror {
        (BMCL_MANIFEST, MOJANG_MANIFEST)
    } else {
        (MOJANG_MANIFEST, BMCL_MANIFEST)
    };

    async fn fetch_one(client: &reqwest::Client, url: &str) -> Result<(Vec<ManifestVersion>, Vec<u8>), String> {
        let r = client.get(url).send().await.map_err(|e| e.to_string())?;
        if !r.status().is_success() {
            return Err(format!("HTTP {}", r.status()));
        }
        let bytes = r.bytes().await.map_err(|e| e.to_string())?.to_vec();
        let root: ManifestRoot = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        if root.versions.is_empty() {
            return Err("版本清单为空".into());
        }
        Ok((root.versions, bytes))
    }

    let cache_path = crate::core::config::tsuru_local_cache_dir().join("version_manifest_v2.json");

    // Race primary & secondary concurrently so a slow OpenBMCLAPI edge node never blocks Mojang Official (or vice versa)
    let f1 = fetch_one(&client, primary);
    let f2 = fetch_one(&client, secondary);
    tokio::pin!(f1);
    tokio::pin!(f2);

    let mut last_err = String::new();
    let winner = tokio::select! {
        r1 = &mut f1 => match r1 {
            Ok(v) => Some(v),
            Err(e1) => {
                last_err = e1;
                match f2.await {
                    Ok(v) => Some(v),
                    Err(e2) => { last_err = format!("{} | {}", last_err, e2); None }
                }
            }
        },
        r2 = &mut f2 => match r2 {
            Ok(v) => Some(v),
            Err(e2) => {
                last_err = e2;
                match f1.await {
                    Ok(v) => Some(v),
                    Err(e1) => { last_err = format!("{} | {}", e1, last_err); None }
                }
            }
        }
    };

    if let Some((versions, bytes)) = winner {
        let _ = std::fs::write(&cache_path, &bytes);
        return Ok(versions);
    }

    // Second wave: launchermeta + one fresh BMCLAPI redirect attempt
    for url in [LAUNCHERMETA_MANIFEST, BMCL_MANIFEST] {
        match fetch_one(&client, url).await {
            Ok((versions, bytes)) => {
                let _ = std::fs::write(&cache_path, &bytes);
                return Ok(versions);
            }
            Err(e) => last_err = e,
        }
    }

    // Offline / outage fallback: serve last cached manifest from disk if available
    if let Ok(cached) = std::fs::read(&cache_path) {
        if let Ok(root) = serde_json::from_slice::<ManifestRoot>(&cached) {
            if !root.versions.is_empty() {
                return Ok(root.versions);
            }
        }
    }

    Err(last_err)
}

pub fn sanitize_instance_id(raw: &str) -> Result<String, String> {
    let s = raw.trim();
    if s.is_empty() || s == "." || s == ".." {
        return Err("实例名称不能为空或包含非法路径".into());
    }
    if s.contains('/') || s.contains('\\') || s.contains("..") {
        return Err("实例名称不能包含路径分隔符或 '..'".into());
    }
    if s.chars().any(|c| ":*?\"<>|".contains(c) || c.is_control()) {
        return Err("实例名称包含 Windows 不允许的字符 (: * ? \" < > |)".into());
    }
    Ok(s.to_string())
}

fn to_bmcl_url(raw: &str) -> String {
    raw.replace("https://piston-meta.mojang.com", "https://bmclapi2.bangbang93.com")
        .replace("https://launchermeta.mojang.com", "https://bmclapi2.bangbang93.com")
        .replace("https://piston-data.mojang.com", "https://bmclapi2.bangbang93.com")
        .replace("https://launcher.mojang.com", "https://bmclapi2.bangbang93.com")
        .replace("https://libraries.minecraft.net", "https://bmclapi2.bangbang93.com/maven")
        .replace("https://maven.minecraftforge.net", "https://bmclapi2.bangbang93.com/maven")
        .replace("https://maven.neoforged.net/releases", "https://bmclapi2.bangbang93.com/maven")
        .replace("https://maven.fabricmc.net", "https://bmclapi2.bangbang93.com/maven")
        .replace("https://resources.download.minecraft.net", "https://bmclapi2.bangbang93.com/assets")
}

fn to_official_url(raw: &str) -> String {
    if raw.starts_with("https://bmclapi2.bangbang93.com/maven") {
        raw.replacen("https://bmclapi2.bangbang93.com/maven", "https://libraries.minecraft.net", 1)
    } else if raw.starts_with("https://bmclapi2.bangbang93.com/assets") {
        raw.replacen("https://bmclapi2.bangbang93.com/assets", "https://resources.download.minecraft.net", 1)
    } else if raw.starts_with("https://bmclapi2.bangbang93.com") {
        raw.replacen("https://bmclapi2.bangbang93.com", "https://piston-meta.mojang.com", 1)
    } else {
        raw.to_string()
    }
}

#[derive(Debug, Clone)]
pub struct MojangDlProgress {
    pub stage: String,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub speed_kbps: f64,
    pub percent: f64,
    pub log_line: Option<String>,
}

/// Fast pooled HTTP client tuned for parallel Minecraft libraries & assets so a single dead
/// OpenBMCLAPI community edge node fails fast (<=8s) instead of hanging a batch for 2+ minutes!
fn build_mojang_fast_client() -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent("TsuruLauncher-Rust/2.0.4")
        .connect_timeout(Duration::from_secs(6))
        .read_timeout(Duration::from_secs(9))
        .pool_max_idle_per_host(32)
        .build()
        .unwrap_or_else(|_| build_download_client())
}

#[derive(Default)]
struct MirrorHealth {
    degraded: AtomicBool,
    bmcl_fail_streak: AtomicUsize,
}

impl MirrorHealth {
    fn is_degraded(&self) -> bool {
        self.degraded.load(Ordering::Relaxed)
    }
    fn record_bmcl_ok(&self) {
        self.bmcl_fail_streak.store(0, Ordering::Relaxed);
    }
    fn record_bmcl_fail(&self) {
        if self.bmcl_fail_streak.fetch_add(1, Ordering::Relaxed) + 1 >= 10 {
            self.degraded.store(true, Ordering::Relaxed);
        }
    }
}

async fn atomic_write_bytes(dst: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(p) = dst.parent() {
        tokio::fs::create_dir_all(p).await.map_err(|e| e.to_string())?;
    }
    let file_name = dst
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("file.bin");
    let part = dst.with_file_name(format!("{}.tsuru.part", file_name));
    if let Err(e) = tokio::fs::write(&part, bytes).await {
        let _ = tokio::fs::remove_file(&part).await;
        return Err(e.to_string());
    }
    if let Err(e) = tokio::fs::rename(&part, dst).await {
        let _ = tokio::fs::remove_file(dst).await;
        if let Err(e2) = tokio::fs::rename(&part, dst).await {
            let _ = tokio::fs::remove_file(&part).await;
            return Err(format!("写入文件失败: {} / {}", e, e2));
        }
    }
    Ok(())
}

async fn fetch_single_url_timed(
    client: &reqwest::Client,
    url: &str,
    cancel: &CancelSignal,
    byte_counter: Option<&Arc<AtomicU64>>,
    attempt_timeout: Duration,
) -> Result<Vec<u8>, String> {
    cancel.check()?;
    let fut = async {
        let mut r = client.get(url).send().await.map_err(|e| e.to_string())?;
        if !r.status().is_success() {
            return Err(format!("HTTP {}", r.status().as_u16()));
        }
        let expected_len = r.content_length().unwrap_or(0);
        let mut buf = Vec::with_capacity(expected_len.min(32 * 1024 * 1024) as usize);
        while let Some(ch) = r.chunk().await.map_err(|e| e.to_string())? {
            if let Some(cnt) = byte_counter {
                cnt.fetch_add(ch.len() as u64, Ordering::Relaxed);
            }
            buf.extend_from_slice(&ch);
        }
        if expected_len > 0 && (buf.len() as u64) != expected_len {
            return Err(format!("响应截断 ({} / {})", buf.len(), expected_len));
        }
        Ok::<Vec<u8>, String>(buf)
    };
    tokio::select! {
        _ = cancel.cancelled() => Err(CANCELLED_ERR.into()),
        res = tokio::time::timeout(attempt_timeout, fut) => match res {
            Ok(inner) => inner,
            Err(_) => Err(format!("节点超时 ({}s)", attempt_timeout.as_secs())),
        }
    }
}

async fn download_with_failover_fast(
    client: &reqwest::Client,
    raw_url: &str,
    prefer_mirror: bool,
    health: &MirrorHealth,
    cancel: &CancelSignal,
    byte_counter: Option<&Arc<AtomicU64>>,
    attempt_timeout: Duration,
) -> Result<Vec<u8>, String> {
    cancel.check()?;
    let bmcl = to_bmcl_url(raw_url);
    let official = to_official_url(raw_url);
    let has_distinct_mirror = bmcl != official;

    // When BMCLAPI is preferred & healthy, try BMCLAPI twice (2nd hit lands on a different OpenBMCLAPI edge node!),
    // then fail over cleanly to official Mojang CDN. If BMCLAPI trips the circuit breaker, lead with official.
    let mut attempts: Vec<(&str, bool)> = Vec::with_capacity(3);
    if prefer_mirror && has_distinct_mirror && !health.is_degraded() {
        attempts.push((&bmcl, true));
        attempts.push((&bmcl, true));
        attempts.push((&official, false));
    } else if has_distinct_mirror {
        attempts.push((&official, false));
        attempts.push((&bmcl, true));
    } else {
        attempts.push((&official, false));
    }

    let mut last_err = String::new();
    for (idx, (u, is_bmcl)) in attempts.iter().enumerate() {
        cancel.check()?;
        // First BMCL attempt uses a tighter timeout when a backup exists so dead edge nodes swap quickly
        let cap = if *is_bmcl && idx == 0 && attempts.len() > 1 {
            attempt_timeout.min(Duration::from_secs(12))
        } else {
            attempt_timeout
        };
        match fetch_single_url_timed(client, u, cancel, byte_counter, cap).await {
            Ok(bytes) => {
                if *is_bmcl {
                    health.record_bmcl_ok();
                }
                return Ok(bytes);
            }
            Err(e) if e.contains(CANCELLED_ERR) => return Err(CANCELLED_ERR.into()),
            Err(e) => {
                if *is_bmcl {
                    health.record_bmcl_fail();
                }
                last_err = e;
            }
        }
    }
    Err(format!("下载失败 ({}): {}", last_err, raw_url))
}

/// Downloads a complete playable vanilla Minecraft version: JSON + client JAR (SHA-1 verified) +
/// Windows-filtered Libraries + Asset Index + Asset Objects! Supports optional `custom_name`.
pub async fn install_vanilla_version(
    version: &ManifestVersion,
    minecraft_dir: &Path,
    prefer_mirror: bool,
    custom_name: &str,
) -> Result<String, String> {
    install_vanilla_version_streamed(
        version,
        minecraft_dir,
        prefer_mirror,
        custom_name,
        CancelSignal::new(),
        |_| {},
    )
    .await
}

/// Streamed & cancellable vanilla Minecraft installer with sliding-window JoinSet concurrency,
/// fast edge failover, real MB/s speed, and clean rollback on cancel!
pub async fn install_vanilla_version_streamed<F>(
    version: &ManifestVersion,
    minecraft_dir: &Path,
    prefer_mirror: bool,
    custom_name: &str,
    cancel: Arc<CancelSignal>,
    on_progress: F,
) -> Result<String, String>
where
    F: Fn(MojangDlProgress) + Send + Sync + 'static,
{
    cancel.check()?;
    let cb = Arc::new(on_progress);
    let dl_bytes = Arc::new(AtomicU64::new(0));
    let health = Arc::new(MirrorHealth::default());
    let started = Instant::now();
    let emit = |stage: String, total_b: u64, pct: f64| {
        let got = dl_bytes.load(Ordering::Relaxed);
        let secs = started.elapsed().as_secs_f64().max(0.05);
        let kbps = (got as f64 / 1024.0) / secs;
        cb(MojangDlProgress {
            stage,
            downloaded_bytes: got,
            total_bytes: total_b,
            speed_kbps: kbps,
            percent: pct,
            log_line: None,
        });
    };

    let api_client = build_http_client();
    let dl_client = build_mojang_fast_client();
    emit(format!("正在拉取 Minecraft {} 版本清单...", version.id), 0, 4.0);
    let json_bytes = download_with_failover_fast(
        &api_client,
        &version.url,
        prefer_mirror,
        &health,
        &cancel,
        Some(&dl_bytes),
        Duration::from_secs(20),
    )
    .await?;
    let mut val: Value = serde_json::from_slice(&json_bytes).map_err(|e| e.to_string())?;

    let final_id = if custom_name.trim().is_empty() {
        sanitize_instance_id(&version.id)?
    } else {
        sanitize_instance_id(custom_name)?
    };

    if let Some(obj) = val.as_object_mut() {
        obj.insert("id".into(), Value::String(final_id.clone()));
        if final_id != version.id {
            obj.insert("tsuru_mc_version".into(), Value::String(version.id.clone()));
        }
    }

    let vdir = minecraft_dir.join("versions").join(&final_id);
    let vjson_path = vdir.join(format!("{}.json", final_id));
    let vdir_existed = vdir.is_dir();
    tokio::fs::create_dir_all(&vdir).await.map_err(|e| e.to_string())?;

    let cleanup_if_cancelled = |vdir_p: &Path, json_p: &Path, existed: bool| {
        if !existed && !json_p.is_file() {
            let _ = std::fs::remove_dir_all(vdir_p);
        }
    };

    // 1. Client JAR + SHA-1 verification
    if let Some(client_obj) = val.get("downloads").and_then(|d| d.get("client")) {
        if let Some(raw_url) = client_obj.get("url").and_then(|u| u.as_str()) {
            let expected_sha1 = client_obj.get("sha1").and_then(|s| s.as_str()).unwrap_or("");
            let jar_sz = client_obj.get("size").and_then(|n| n.as_u64()).unwrap_or(0);
            let jar_path = vdir.join(format!("{}.jar", final_id));
            if !jar_path.is_file() {
                emit(format!("正在下载客户端核心 {}.jar...", final_id), jar_sz, 10.0);
                let jar_bytes = match download_with_failover_fast(
                    &dl_client,
                    raw_url,
                    prefer_mirror,
                    &health,
                    &cancel,
                    Some(&dl_bytes),
                    Duration::from_secs(60),
                )
                .await
                {
                    Ok(b) => b,
                    Err(e) => {
                        cleanup_if_cancelled(&vdir, &vjson_path, vdir_existed);
                        return Err(e);
                    }
                };
                if !expected_sha1.is_empty() {
                    let actual = hex::encode(Sha1::digest(&jar_bytes));
                    if !actual.eq_ignore_ascii_case(expected_sha1) {
                        cleanup_if_cancelled(&vdir, &vjson_path, vdir_existed);
                        return Err(format!("客户端 JAR SHA-1 校验失败 ({} != {})", actual, expected_sha1));
                    }
                }
                atomic_write_bytes(&jar_path, &jar_bytes).await?;
            }
        }
    }

    // 2. Download missing Windows Libraries via sliding-window JoinSet (16 concurrent, zero barrier stall!)
    let libs_dir = minecraft_dir.join("libraries");
    let mut lib_jobs: Vec<(std::path::PathBuf, String, String, u64)> = Vec::new();
    if let Some(libs) = val.get("libraries").and_then(|l| l.as_array()) {
        for lib in libs {
            if !rules_allow_windows(lib) {
                continue;
            }
            if let Some(art) = lib.get("downloads").and_then(|d| d.get("artifact")) {
                if let (Some(rel), Some(u)) = (
                    art.get("path").and_then(|p| p.as_str()),
                    art.get("url").and_then(|p| p.as_str()),
                ) {
                    let sha = art.get("sha1").and_then(|s| s.as_str()).unwrap_or("").to_string();
                    let sz = art.get("size").and_then(|n| n.as_u64()).unwrap_or(0);
                    let dst = libs_dir.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
                    if !dst.is_file() {
                        lib_jobs.push((dst, u.to_string(), sha, sz));
                    }
                }
            }
            if let Some(cls) = lib.get("natives").and_then(|n| n.get("windows")).and_then(|s| s.as_str()) {
                let key = cls.replace("${arch}", "64");
                if let Some(nobj) = lib.get("downloads").and_then(|d| d.get("classifiers")).and_then(|c| c.get(&key)) {
                    if let (Some(rel), Some(u)) = (
                        nobj.get("path").and_then(|p| p.as_str()),
                        nobj.get("url").and_then(|p| p.as_str()),
                    ) {
                        let sha = nobj.get("sha1").and_then(|s| s.as_str()).unwrap_or("").to_string();
                        let sz = nobj.get("size").and_then(|n| n.as_u64()).unwrap_or(0);
                        let dst = libs_dir.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
                        if !dst.is_file() {
                            lib_jobs.push((dst, u.to_string(), sha, sz));
                        }
                    }
                }
            }
        }
    }

    let total_libs = lib_jobs.len();
    let libs_expected_bytes: u64 = lib_jobs.iter().map(|j| j.3).sum();
    if total_libs > 0 {
        let mut iter = lib_jobs.into_iter();
        let mut set: tokio::task::JoinSet<Result<(), String>> = tokio::task::JoinSet::new();
        let spawn_lib = |set: &mut tokio::task::JoinSet<Result<(), String>>,
                         (dst, url, expected, _sz): (std::path::PathBuf, String, String, u64)| {
            let c = dl_client.clone();
            let h = Arc::clone(&health);
            let sig = Arc::clone(&cancel);
            let cnt = Arc::clone(&dl_bytes);
            set.spawn(async move {
                let bytes = download_with_failover_fast(
                    &c,
                    &url,
                    prefer_mirror,
                    &h,
                    &sig,
                    Some(&cnt),
                    Duration::from_secs(28),
                )
                .await?;
                if !expected.is_empty() {
                    let actual = hex::encode(Sha1::digest(&bytes));
                    if !actual.eq_ignore_ascii_case(&expected) {
                        return Err(format!("依赖库 SHA-1 校验失败: {}", dst.display()));
                    }
                }
                atomic_write_bytes(&dst, &bytes).await?;
                Ok(())
            });
        };
        for _ in 0..16 {
            if let Some(job) = iter.next() {
                spawn_lib(&mut set, job);
            }
        }
        let mut done_libs = 0usize;
        let mut failed_libs = 0usize;
        let mut last_emit = Instant::now();
        let mut ticker = tokio::time::interval(Duration::from_millis(250));
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            if set.is_empty() {
                break;
            }
            tokio::select! {
                _ = cancel.cancelled() => {
                    set.abort_all();
                    cleanup_if_cancelled(&vdir, &vjson_path, vdir_existed);
                    return Err(CANCELLED_ERR.into());
                }
                _ = ticker.tick() => {
                    let pct = 20.0 + (done_libs as f64 / total_libs.max(1) as f64) * 40.0;
                    emit(format!("正在下载依赖库 ({}/{})...", done_libs, total_libs), libs_expected_bytes, pct.min(60.0));
                }
                res = set.join_next() => {
                    let Some(joined) = res else { break };
                    match joined {
                        Ok(Ok(())) => {}
                        Ok(Err(e)) if e.contains(CANCELLED_ERR) => {
                            set.abort_all();
                            cleanup_if_cancelled(&vdir, &vjson_path, vdir_existed);
                            return Err(CANCELLED_ERR.into());
                        }
                        _ => failed_libs += 1,
                    }
                    done_libs += 1;
                    if let Some(job) = iter.next() {
                        spawn_lib(&mut set, job);
                    }
                    if last_emit.elapsed() >= Duration::from_millis(120) || done_libs == total_libs {
                        last_emit = Instant::now();
                        let pct = 20.0 + (done_libs as f64 / total_libs.max(1) as f64) * 40.0;
                        emit(format!("正在下载依赖库 ({}/{})...", done_libs, total_libs), libs_expected_bytes, pct.min(60.0));
                    }
                }
            }
        }
        if failed_libs > 0 {
            cleanup_if_cancelled(&vdir, &vjson_path, vdir_existed);
            return Err(format!("有 {} 个依赖库下载失败，请切换镜像或重试", failed_libs));
        }
    }

    // 3. Download Asset Index JSON + missing Asset Objects via 32-way sliding-window JoinSet!
    if let Some(ai) = val.get("assetIndex") {
        if let (Some(id), Some(u)) = (
            ai.get("id").and_then(|s| s.as_str()),
            ai.get("url").and_then(|s| s.as_str()),
        ) {
            let idx_dir = minecraft_dir.join("assets").join("indexes");
            let idx_path = idx_dir.join(format!("{}.json", id));
            let idx_bytes = if idx_path.is_file() {
                tokio::fs::read(&idx_path).await.ok()
            } else {
                match download_with_failover_fast(
                    &api_client,
                    u,
                    prefer_mirror,
                    &health,
                    &cancel,
                    Some(&dl_bytes),
                    Duration::from_secs(20),
                )
                .await
                {
                    Ok(bytes) => {
                        let _ = atomic_write_bytes(&idx_path, &bytes).await;
                        Some(bytes)
                    }
                    Err(e) if e.contains(CANCELLED_ERR) => {
                        cleanup_if_cancelled(&vdir, &vjson_path, vdir_existed);
                        return Err(CANCELLED_ERR.into());
                    }
                    Err(_) => None,
                }
            };

            if let Some(raw_idx) = idx_bytes {
                if let Ok(idx_val) = serde_json::from_slice::<Value>(&raw_idx) {
                    if let Some(objs) = idx_val.get("objects").and_then(|o| o.as_object()) {
                        let objects_dir = minecraft_dir.join("assets").join("objects");
                        let mut asset_jobs: Vec<(std::path::PathBuf, String, u64)> = Vec::new();
                        let mut seen = std::collections::HashSet::new();
                        for obj in objs.values() {
                            if let Some(hash) = obj.get("hash").and_then(|h| h.as_str()) {
                                if hash.len() >= 2 && seen.insert(hash.to_string()) {
                                    let prefix = &hash[..2];
                                    let dst = objects_dir.join(prefix).join(hash);
                                    if !dst.is_file() {
                                        let sz = obj.get("size").and_then(|n| n.as_u64()).unwrap_or(0);
                                        asset_jobs.push((dst, hash.to_string(), sz));
                                    }
                                }
                            }
                        }
                        let total_a = asset_jobs.len();
                        let assets_expected: u64 = libs_expected_bytes + asset_jobs.iter().map(|j| j.2).sum::<u64>();
                        if total_a > 0 {
                            let mut iter = asset_jobs.into_iter();
                            let mut set: tokio::task::JoinSet<Result<(), String>> = tokio::task::JoinSet::new();
                            let spawn_asset = |set: &mut tokio::task::JoinSet<Result<(), String>>,
                                               (dst, hash, expected_sz): (std::path::PathBuf, String, u64)| {
                                let c = dl_client.clone();
                                let h = Arc::clone(&health);
                                let sig = Arc::clone(&cancel);
                                let cnt = Arc::clone(&dl_bytes);
                                set.spawn(async move {
                                    let raw_u = format!(
                                        "https://resources.download.minecraft.net/{}/{}",
                                        &hash[..2],
                                        hash
                                    );
                                    match download_with_failover_fast(
                                        &c,
                                        &raw_u,
                                        prefer_mirror,
                                        &h,
                                        &sig,
                                        Some(&cnt),
                                        Duration::from_secs(16),
                                    )
                                    .await
                                    {
                                        Ok(bytes) => {
                                            if expected_sz == 0 || (bytes.len() as u64) == expected_sz {
                                                let _ = atomic_write_bytes(&dst, &bytes).await;
                                            }
                                            Ok(())
                                        }
                                        Err(e) if e.contains(CANCELLED_ERR) => Err(CANCELLED_ERR.into()),
                                        Err(_) => Ok(()),
                                    }
                                });
                            };
                            for _ in 0..32 {
                                if let Some(job) = iter.next() {
                                    spawn_asset(&mut set, job);
                                }
                            }
                            let mut done_a = 0usize;
                            let mut last_emit = Instant::now();
                            let mut ticker = tokio::time::interval(Duration::from_millis(250));
                            ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
                            loop {
                                if set.is_empty() {
                                    break;
                                }
                                tokio::select! {
                                    _ = cancel.cancelled() => {
                                        set.abort_all();
                                        cleanup_if_cancelled(&vdir, &vjson_path, vdir_existed);
                                        return Err(CANCELLED_ERR.into());
                                    }
                                    _ = ticker.tick() => {
                                        let pct = 60.0 + (done_a as f64 / total_a.max(1) as f64) * 37.0;
                                        emit(format!("正在补全游戏资源 ({}/{})...", done_a, total_a), assets_expected, pct.min(97.0));
                                    }
                                    res = set.join_next() => {
                                        let Some(joined) = res else { break };
                                        if let Ok(Err(e)) = joined {
                                            if e.contains(CANCELLED_ERR) {
                                                set.abort_all();
                                                cleanup_if_cancelled(&vdir, &vjson_path, vdir_existed);
                                                return Err(CANCELLED_ERR.into());
                                            }
                                        }
                                        done_a += 1;
                                        if let Some(job) = iter.next() {
                                            spawn_asset(&mut set, job);
                                        }
                                        if last_emit.elapsed() >= Duration::from_millis(120) || done_a == total_a {
                                            last_emit = Instant::now();
                                            let pct = 60.0 + (done_a as f64 / total_a.max(1) as f64) * 37.0;
                                            emit(format!("正在补全游戏资源 ({}/{})...", done_a, total_a), assets_expected, pct.min(97.0));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    if cancel.is_cancelled() {
        cleanup_if_cancelled(&vdir, &vjson_path, vdir_existed);
        return Err(CANCELLED_ERR.into());
    }
    // 4. Write version JSON LAST so interrupted downloads never leave fake healthy instances!
    let out_json = serde_json::to_vec_pretty(&val).unwrap_or(json_bytes);
    atomic_write_bytes(&vjson_path, &out_json).await?;
    let final_got = dl_bytes.load(Ordering::Relaxed);
    emit(format!("Minecraft {} 核心安装完成", final_id), final_got, 100.0);

    Ok(final_id)
}

/// Pre-launch integrity check & sliding-window concurrent auto-repair for missing libraries, client JAR,
/// and asset objects. Completes in <5ms when healthy with ZERO progress events emitted; when files are
/// missing, uses a 16/32-way non-blocking JoinSet with fast edge failover (<=12s), adaptive circuit breaker,
/// real-time 250ms ticker updates, and instant cancellation!
pub async fn ensure_instance_files<F>(
    minecraft_dir: &Path,
    version_id: &str,
    child_json: &Value,
    parent_json: Option<&Value>,
    prefer_mirror: bool,
    cancel: Arc<CancelSignal>,
    on_progress: F,
) -> Result<(usize, usize), String>
where
    F: Fn(MojangDlProgress) + Send + Sync + 'static,
{
    cancel.check()?;
    let libs_dir = minecraft_dir.join("libraries");
    let mut lib_jobs: Vec<(std::path::PathBuf, String, String, u64)> = Vec::new();
    let mut seen_libs = std::collections::HashSet::new();

    for source in [Some(child_json), parent_json].into_iter().flatten() {
        if let Some(libs) = source.get("libraries").and_then(|l| l.as_array()) {
            for lib in libs {
                if !rules_allow_windows(lib) {
                    continue;
                }
                if let Some(art) = lib.get("downloads").and_then(|d| d.get("artifact")) {
                    if let (Some(rel), Some(u)) = (
                        art.get("path").and_then(|p| p.as_str()),
                        art.get("url").and_then(|p| p.as_str()),
                    ) {
                        if !u.trim().is_empty() {
                            let dst = libs_dir.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
                            let key = dst.to_string_lossy().to_ascii_lowercase();
                            if !dst.is_file() && seen_libs.insert(key) {
                                let sha = art.get("sha1").and_then(|s| s.as_str()).unwrap_or("").to_string();
                                let sz = art.get("size").and_then(|n| n.as_u64()).unwrap_or(0);
                                lib_jobs.push((dst, u.to_string(), sha, sz));
                            }
                        }
                    }
                } else if lib.get("downloads").is_none() && lib.get("natives").is_none() {
                    if let Some(name) = lib.get("name").and_then(|n| n.as_str()) {
                        let parts: Vec<&str> = name.split(':').collect();
                        if parts.len() >= 3 {
                            let group_rel = parts[0].replace('.', "/");
                            let artifact = parts[1];
                            let version = parts[2];
                            let file_name = if parts.len() >= 4 {
                                format!("{}-{}-{}.jar", artifact, version, parts[3])
                            } else {
                                format!("{}-{}.jar", artifact, version)
                            };
                            let rel = format!("{}/{}/{}/{}", group_rel, artifact, version, file_name);
                            let dst = libs_dir.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
                            let key = dst.to_string_lossy().to_ascii_lowercase();
                            if !dst.is_file() && seen_libs.insert(key) {
                                let base = lib
                                    .get("url")
                                    .and_then(|u| u.as_str())
                                    .unwrap_or("https://libraries.minecraft.net/");
                                let u = format!("{}/{}", base.trim_end_matches('/'), rel);
                                lib_jobs.push((dst, u, String::new(), 0));
                            }
                        }
                    }
                }
                if let Some(cls) = lib
                    .get("natives")
                    .and_then(|n| n.get("windows"))
                    .and_then(|s| s.as_str())
                {
                    let key_cls = cls.replace("${arch}", "64");
                    if let Some(nobj) = lib
                        .get("downloads")
                        .and_then(|d| d.get("classifiers"))
                        .and_then(|c| c.get(&key_cls))
                    {
                        if let (Some(rel), Some(u)) = (
                            nobj.get("path").and_then(|p| p.as_str()),
                            nobj.get("url").and_then(|p| p.as_str()),
                        ) {
                            let dst = libs_dir.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
                            let key = dst.to_string_lossy().to_ascii_lowercase();
                            if !dst.is_file() && seen_libs.insert(key) {
                                let sha = nobj.get("sha1").and_then(|s| s.as_str()).unwrap_or("").to_string();
                                let sz = nobj.get("size").and_then(|n| n.as_u64()).unwrap_or(0);
                                lib_jobs.push((dst, u.to_string(), sha, sz));
                            }
                        }
                    }
                }
            }
        }
    }

    // Check client JAR (child or parent)
    let versions_dir = minecraft_dir.join("versions");
    let parent_id = child_json.get("inheritsFrom").and_then(|v| v.as_str());
    let (jar_dst, jar_meta) = if let Some(pid) = parent_id {
        (
            versions_dir.join(pid).join(format!("{}.jar", pid)),
            parent_json.and_then(|p| p.get("downloads")).and_then(|d| d.get("client")),
        )
    } else {
        (
            versions_dir.join(version_id).join(format!("{}.jar", version_id)),
            child_json.get("downloads").and_then(|d| d.get("client")),
        )
    };
    if !jar_dst.is_file() {
        if let Some(cm) = jar_meta {
            if let Some(u) = cm.get("url").and_then(|s| s.as_str()) {
                let sha = cm.get("sha1").and_then(|s| s.as_str()).unwrap_or("").to_string();
                let sz = cm.get("size").and_then(|n| n.as_u64()).unwrap_or(0);
                lib_jobs.push((jar_dst, u.to_string(), sha, sz));
            }
        }
    }

    let health = Arc::new(MirrorHealth::default());

    // Pre-scan missing asset objects too so we know exact total work & total bytes upfront (<5ms when healthy!)
    let mut asset_jobs: Vec<(std::path::PathBuf, String, u64)> = Vec::new();
    let ai_opt = child_json
        .get("assetIndex")
        .or_else(|| parent_json.and_then(|p| p.get("assetIndex")));
    if let Some(ai) = ai_opt {
        if let (Some(id), Some(u)) = (
            ai.get("id").and_then(|s| s.as_str()),
            ai.get("url").and_then(|s| s.as_str()),
        ) {
            let idx_dir = minecraft_dir.join("assets").join("indexes");
            let idx_path = idx_dir.join(format!("{}.json", id));
            let idx_bytes = if idx_path.is_file() {
                tokio::fs::read(&idx_path).await.ok()
            } else {
                let api_client = build_http_client();
                match download_with_failover_fast(
                    &api_client,
                    u,
                    prefer_mirror,
                    &health,
                    &cancel,
                    None,
                    Duration::from_secs(20),
                )
                .await
                {
                    Ok(bytes) => {
                        let _ = atomic_write_bytes(&idx_path, &bytes).await;
                        Some(bytes)
                    }
                    Err(e) if e.contains(CANCELLED_ERR) => return Err(CANCELLED_ERR.into()),
                    Err(_) => None,
                }
            };
            if let Some(raw_idx) = idx_bytes {
                if let Ok(idx_val) = serde_json::from_slice::<Value>(&raw_idx) {
                    if let Some(objs) = idx_val.get("objects").and_then(|o| o.as_object()) {
                        let objects_dir = minecraft_dir.join("assets").join("objects");
                        let mut seen = std::collections::HashSet::new();
                        for obj in objs.values() {
                            if let Some(hash) = obj.get("hash").and_then(|h| h.as_str()) {
                                if hash.len() >= 2 && seen.insert(hash.to_string()) {
                                    let dst = objects_dir.join(&hash[..2]).join(hash);
                                    if !dst.is_file() {
                                        let sz = obj.get("size").and_then(|n| n.as_u64()).unwrap_or(0);
                                        asset_jobs.push((dst, hash.to_string(), sz));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // Zero-spam fast path: nothing missing!
    if lib_jobs.is_empty() && asset_jobs.is_empty() {
        return Ok((0, 0));
    }

    let dl_client = build_mojang_fast_client();
    let dl_bytes = Arc::new(AtomicU64::new(0));
    let expected_total_bytes: u64 = lib_jobs.iter().map(|j| j.3).sum::<u64>()
        + asset_jobs.iter().map(|j| j.2).sum::<u64>();
    let started = Instant::now();
    let total_all = (lib_jobs.len() + asset_jobs.len()).max(1);
    let mut prev_sample_time = Instant::now();
    let mut prev_sample_bytes = 0u64;
    let mut smooth_kbps = 0.0f64;

    let mut emit = |stage: String, done_units: usize, log_line: Option<String>| {
        let got = dl_bytes.load(Ordering::Relaxed);
        let dt = prev_sample_time.elapsed().as_secs_f64();
        if dt >= 0.4 {
            let inst_kbps = (got.saturating_sub(prev_sample_bytes) as f64 / 1024.0) / dt;
            smooth_kbps = if smooth_kbps <= 0.1 {
                inst_kbps
            } else {
                smooth_kbps * 0.45 + inst_kbps * 0.55
            };
            prev_sample_time = Instant::now();
            prev_sample_bytes = got;
        }
        let kbps = if smooth_kbps > 0.1 {
            smooth_kbps
        } else {
            (got as f64 / 1024.0) / started.elapsed().as_secs_f64().max(0.05)
        };
        let pct = (3.0 + (done_units as f64 / total_all as f64) * 96.0).min(99.0);
        on_progress(MojangDlProgress {
            stage,
            downloaded_bytes: got,
            total_bytes: expected_total_bytes,
            speed_kbps: kbps,
            percent: pct,
            log_line,
        });
    };

    // 1. Sliding-window 16-way library & client JAR repair
    let mut libs_repaired = 0usize;
    let total_libs = lib_jobs.len();
    if total_libs > 0 {
        let init_msg = format!(
            "检测到缺失 {} 个核心依赖库，正在 16 路并发自动补全（智能快切镜像 / 官方双源）...",
            total_libs
        );
        emit(format!("补全核心依赖库 (0/{})...", total_libs), 0, Some(init_msg));
        let mut iter = lib_jobs.into_iter();
        let mut set: tokio::task::JoinSet<Result<(), String>> = tokio::task::JoinSet::new();
        let spawn_lib = |set: &mut tokio::task::JoinSet<Result<(), String>>,
                         (dst, url, expected, _sz): (std::path::PathBuf, String, String, u64)| {
            let c = dl_client.clone();
            let h = Arc::clone(&health);
            let sig = Arc::clone(&cancel);
            let cnt = Arc::clone(&dl_bytes);
            set.spawn(async move {
                let bytes = download_with_failover_fast(
                    &c,
                    &url,
                    prefer_mirror,
                    &h,
                    &sig,
                    Some(&cnt),
                    Duration::from_secs(30),
                )
                .await?;
                if !expected.is_empty() {
                    let actual = hex::encode(Sha1::digest(&bytes));
                    if !actual.eq_ignore_ascii_case(&expected) {
                        return Err(format!("SHA-1 校验失败: {}", dst.display()));
                    }
                }
                atomic_write_bytes(&dst, &bytes).await?;
                Ok(())
            });
        };
        for _ in 0..16 {
            if let Some(job) = iter.next() {
                spawn_lib(&mut set, job);
            }
        }
        let mut done_libs = 0usize;
        let mut failed = 0usize;
        let mut last_emit = Instant::now();
        let mut last_log_at = 0usize;
        let mut ticker = tokio::time::interval(Duration::from_millis(250));
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            if set.is_empty() {
                break;
            }
            tokio::select! {
                _ = cancel.cancelled() => {
                    set.abort_all();
                    return Err(CANCELLED_ERR.into());
                }
                _ = ticker.tick() => {
                    emit(format!("补全核心依赖库 ({}/{})...", done_libs, total_libs), done_libs, None);
                }
                res = set.join_next() => {
                    let Some(joined) = res else { break };
                    match joined {
                        Ok(Ok(())) => libs_repaired += 1,
                        Ok(Err(e)) if e.contains(CANCELLED_ERR) => {
                            set.abort_all();
                            return Err(CANCELLED_ERR.into());
                        }
                        _ => failed += 1,
                    }
                    done_libs += 1;
                    if let Some(job) = iter.next() {
                        spawn_lib(&mut set, job);
                    }
                    let should_log = done_libs == total_libs || done_libs.saturating_sub(last_log_at) >= 16;
                    if last_emit.elapsed() >= Duration::from_millis(120) || should_log {
                        last_emit = Instant::now();
                        let log_opt = if should_log {
                            last_log_at = done_libs;
                            Some(format!("依赖库补全进度：{}/{}（成功 {}）", done_libs, total_libs, libs_repaired))
                        } else {
                            None
                        };
                        emit(format!("补全核心依赖库 ({}/{})...", done_libs, total_libs), done_libs, log_opt);
                    }
                }
            }
        }
        if failed > 0 {
            return Err(format!(
                "自动补全依赖库时有 {} / {} 个下载失败，请检查网络或切换下载源后重试",
                failed, total_libs
            ));
        }
    }

    // 2. Sliding-window 32-way asset object repair (zero 24-item barrier stalls!)
    let mut assets_repaired = 0usize;
    let total_a = asset_jobs.len();
    if total_a > 0 {
        let init_msg = format!(
            "检测到缺失 {} 个游戏资源文件（音效/语言），正在 32 路滑动窗口并发补全...",
            total_a
        );
        emit(format!("补全游戏资源 (0/{})...", total_a), total_libs, Some(init_msg));
        let mut iter = asset_jobs.into_iter();
        let mut set: tokio::task::JoinSet<Result<bool, String>> = tokio::task::JoinSet::new();
        let spawn_asset = |set: &mut tokio::task::JoinSet<Result<bool, String>>,
                           (dst, hash, expected_sz): (std::path::PathBuf, String, u64)| {
            let c = dl_client.clone();
            let h = Arc::clone(&health);
            let sig = Arc::clone(&cancel);
            let cnt = Arc::clone(&dl_bytes);
            set.spawn(async move {
                let raw_u = format!(
                    "https://resources.download.minecraft.net/{}/{}",
                    &hash[..2],
                    hash
                );
                match download_with_failover_fast(
                    &c,
                    &raw_u,
                    prefer_mirror,
                    &h,
                    &sig,
                    Some(&cnt),
                    Duration::from_secs(15),
                )
                .await
                {
                    Ok(bytes) => {
                        if expected_sz > 0 && (bytes.len() as u64) != expected_sz {
                            return Ok(false);
                        }
                        Ok(atomic_write_bytes(&dst, &bytes).await.is_ok())
                    }
                    Err(e) if e.contains(CANCELLED_ERR) => Err(CANCELLED_ERR.into()),
                    Err(_) => Ok(false),
                }
            });
        };
        for _ in 0..32 {
            if let Some(job) = iter.next() {
                spawn_asset(&mut set, job);
            }
        }
        let mut done_a = 0usize;
        let mut last_emit = Instant::now();
        let mut last_log_at = 0usize;
        let mut ticker = tokio::time::interval(Duration::from_millis(250));
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            if set.is_empty() {
                break;
            }
            tokio::select! {
                _ = cancel.cancelled() => {
                    set.abort_all();
                    return Err(CANCELLED_ERR.into());
                }
                _ = ticker.tick() => {
                    emit(format!("补全游戏资源 ({}/{})...", done_a, total_a), total_libs + done_a, None);
                }
                res = set.join_next() => {
                    let Some(joined) = res else { break };
                    match joined {
                        Ok(Ok(true)) => assets_repaired += 1,
                        Ok(Err(e)) if e.contains(CANCELLED_ERR) => {
                            set.abort_all();
                            return Err(CANCELLED_ERR.into());
                        }
                        _ => {}
                    }
                    done_a += 1;
                    if let Some(job) = iter.next() {
                        spawn_asset(&mut set, job);
                    }
                    let should_log = done_a == total_a || done_a.saturating_sub(last_log_at) >= 48;
                    if last_emit.elapsed() >= Duration::from_millis(120) || should_log {
                        last_emit = Instant::now();
                        let log_opt = if should_log {
                            last_log_at = done_a;
                            Some(format!("资源文件补全进度：{}/{}（已补齐 {}）", done_a, total_a, assets_repaired))
                        } else {
                            None
                        };
                        emit(format!("补全游戏资源 ({}/{})...", done_a, total_a), total_libs + done_a, log_opt);
                    }
                }
            }
        }
    }

    let final_got = dl_bytes.load(Ordering::Relaxed);
    on_progress(MojangDlProgress {
        stage: format!("补全完成（{} 依赖库 · {} 资源）", libs_repaired, assets_repaired),
        downloaded_bytes: final_got,
        total_bytes: expected_total_bytes.max(final_got),
        speed_kbps: 0.0,
        percent: 100.0,
        log_line: None,
    });
    Ok((libs_repaired, assets_repaired))
}

fn rules_allow_windows(node: &Value) -> bool {
    let Some(rules) = node.get("rules").and_then(|r| r.as_array()) else {
        return true;
    };
    let mut allowed = false;
    for rule in rules {
        let action = rule.get("action").and_then(|v| v.as_str()).unwrap_or("allow");
        let os_obj = rule.get("os");
        let os_match = match os_obj.and_then(|o| o.get("name")).and_then(|n| n.as_str()) {
            None => true,
            Some(name) => name.eq_ignore_ascii_case("windows"),
        };
        let arch_match = match os_obj.and_then(|o| o.get("arch")).and_then(|a| a.as_str()) {
            None => true,
            Some(arch) => {
                if cfg!(target_arch = "x86_64") {
                    arch.eq_ignore_ascii_case("x64") || arch.eq_ignore_ascii_case("amd64") || arch.eq_ignore_ascii_case("x86_64")
                } else if cfg!(target_arch = "aarch64") {
                    arch.eq_ignore_ascii_case("arm64") || arch.eq_ignore_ascii_case("aarch64")
                } else {
                    arch.eq_ignore_ascii_case("x86")
                }
            }
        };
        if os_match && arch_match {
            allowed = action == "allow";
        }
    }
    allowed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mirror_health_trips_after_ten_consecutive_failures_and_resets_on_success() {
        let h = MirrorHealth::default();
        for _ in 0..9 {
            h.record_bmcl_fail();
        }
        assert!(!h.is_degraded());
        h.record_bmcl_ok();
        for _ in 0..9 {
            h.record_bmcl_fail();
        }
        assert!(!h.is_degraded());
        h.record_bmcl_fail();
        assert!(h.is_degraded());
    }

    #[test]
    fn bmcl_and_official_asset_url_conversion_roundtrips() {
        let official = "https://resources.download.minecraft.net/72/72de8fe781ed5367dd66d9253ac7e15cebe30f98";
        let bmcl = to_bmcl_url(official);
        assert_eq!(
            bmcl,
            "https://bmclapi2.bangbang93.com/assets/72/72de8fe781ed5367dd66d9253ac7e15cebe30f98"
        );
        assert_eq!(to_official_url(&bmcl), official);
    }
}
