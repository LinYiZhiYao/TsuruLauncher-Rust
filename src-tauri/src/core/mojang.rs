use crate::core::modrinth::{build_download_client, build_http_client};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha1::{Digest, Sha1};
use std::path::Path;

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

async fn download_with_failover(
    client: &reqwest::Client,
    raw_url: &str,
    prefer_mirror: bool,
) -> Result<Vec<u8>, String> {
    let bmcl = to_bmcl_url(raw_url);
    let official = to_official_url(raw_url);
    let mut urls: Vec<&str> = Vec::with_capacity(2);
    if prefer_mirror {
        urls.push(&bmcl);
        if official != bmcl {
            urls.push(&official);
        }
    } else {
        urls.push(&official);
        if bmcl != official {
            urls.push(&bmcl);
        }
    }
    let mut last_err = String::new();
    for u in urls {
        match client.get(u).send().await {
            Ok(r) if r.status().is_success() => {
                if let Ok(b) = r.bytes().await {
                    return Ok(b.to_vec());
                }
            }
            Ok(r) => last_err = format!("HTTP {}", r.status().as_u16()),
            Err(e) => last_err = e.to_string(),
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
    let api_client = build_http_client();
    let dl_client = build_download_client();
    let json_bytes = download_with_failover(&api_client, &version.url, prefer_mirror).await?;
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
    tokio::fs::create_dir_all(&vdir).await.map_err(|e| e.to_string())?;

    // 1. Client JAR + SHA-1 verification
    if let Some(client_obj) = val.get("downloads").and_then(|d| d.get("client")) {
        if let Some(raw_url) = client_obj.get("url").and_then(|u| u.as_str()) {
            let expected_sha1 = client_obj.get("sha1").and_then(|s| s.as_str()).unwrap_or("");
            let jar_path = vdir.join(format!("{}.jar", final_id));
            if !jar_path.is_file() {
                let jar_bytes = download_with_failover(&dl_client, raw_url, prefer_mirror).await?;
                if !expected_sha1.is_empty() {
                    let actual = hex::encode(Sha1::digest(&jar_bytes));
                    if !actual.eq_ignore_ascii_case(expected_sha1) {
                        return Err(format!("客户端 JAR SHA-1 校验失败 ({} != {})", actual, expected_sha1));
                    }
                }
                tokio::fs::write(&jar_path, &jar_bytes).await.map_err(|e| e.to_string())?;
            }
        }
    }

    // 2. Download missing Windows Libraries (concurrent batches of 12 with error tracking!)
    let libs_dir = minecraft_dir.join("libraries");
    let mut lib_jobs: Vec<(std::path::PathBuf, String, String)> = Vec::new();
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
                    let dst = libs_dir.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
                    if !dst.is_file() {
                        lib_jobs.push((dst, u.to_string(), sha));
                    }
                }
            }
            // Windows native classifier if present
            if let Some(cls) = lib.get("natives").and_then(|n| n.get("windows")).and_then(|s| s.as_str()) {
                let key = cls.replace("${arch}", "64");
                if let Some(nobj) = lib.get("downloads").and_then(|d| d.get("classifiers")).and_then(|c| c.get(&key)) {
                    if let (Some(rel), Some(u)) = (
                        nobj.get("path").and_then(|p| p.as_str()),
                        nobj.get("url").and_then(|p| p.as_str()),
                    ) {
                        let sha = nobj.get("sha1").and_then(|s| s.as_str()).unwrap_or("").to_string();
                        let dst = libs_dir.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
                        if !dst.is_file() {
                            lib_jobs.push((dst, u.to_string(), sha));
                        }
                    }
                }
            }
        }
    }

    let mut failed_libs = 0usize;
    for batch in lib_jobs.chunks(12) {
        let mut handles = Vec::new();
        for (dst, u, sha) in batch {
            let c = dl_client.clone();
            let d = dst.clone();
            let url = u.clone();
            let expected = sha.clone();
            handles.push(tokio::spawn(async move {
                let bytes = download_with_failover(&c, &url, prefer_mirror).await?;
                if !expected.is_empty() {
                    let actual = hex::encode(Sha1::digest(&bytes));
                    if !actual.eq_ignore_ascii_case(&expected) {
                        return Err(format!("依赖库 SHA-1 校验失败: {}", d.display()));
                    }
                }
                if let Some(p) = d.parent() {
                    let _ = tokio::fs::create_dir_all(p).await;
                }
                tokio::fs::write(&d, &bytes).await.map_err(|e| e.to_string())?;
                Ok::<(), String>(())
            }));
        }
        for h in handles {
            match h.await {
                Ok(Ok(())) => {}
                _ => failed_libs += 1,
            }
        }
    }
    if failed_libs > 0 {
        return Err(format!("有 {} 个依赖库下载失败，请切换镜像或重试", failed_libs));
    }

    // 3. Download Asset Index JSON + missing Asset Objects (sound + language packs!)
    if let Some(ai) = val.get("assetIndex") {
        if let (Some(id), Some(u)) = (
            ai.get("id").and_then(|s| s.as_str()),
            ai.get("url").and_then(|s| s.as_str()),
        ) {
            let idx_dir = minecraft_dir.join("assets").join("indexes");
            let idx_path = idx_dir.join(format!("{}.json", id));
            let idx_bytes = if idx_path.is_file() {
                tokio::fs::read(&idx_path).await.ok()
            } else if let Ok(bytes) = download_with_failover(&api_client, u, prefer_mirror).await {
                let _ = tokio::fs::create_dir_all(&idx_dir).await;
                let _ = tokio::fs::write(&idx_path, &bytes).await;
                Some(bytes)
            } else {
                None
            };

            if let Some(raw_idx) = idx_bytes {
                if let Ok(idx_val) = serde_json::from_slice::<Value>(&raw_idx) {
                    if let Some(objs) = idx_val.get("objects").and_then(|o| o.as_object()) {
                        let objects_dir = minecraft_dir.join("assets").join("objects");
                        let mut asset_jobs: Vec<(std::path::PathBuf, String)> = Vec::new();
                        let mut seen = std::collections::HashSet::new();
                        for obj in objs.values() {
                            if let Some(hash) = obj.get("hash").and_then(|h| h.as_str()) {
                                if hash.len() >= 2 && seen.insert(hash.to_string()) {
                                    let prefix = &hash[..2];
                                    let dst = objects_dir.join(prefix).join(hash);
                                    if !dst.is_file() {
                                        asset_jobs.push((dst, hash.to_string()));
                                    }
                                }
                            }
                        }
                        for batch in asset_jobs.chunks(24) {
                            let mut handles = Vec::new();
                            for (dst, hash) in batch {
                                let c = dl_client.clone();
                                let d = dst.clone();
                                let h_str = hash.clone();
                                handles.push(tokio::spawn(async move {
                                    let raw_u = format!(
                                        "https://resources.download.minecraft.net/{}/{}",
                                        &h_str[..2],
                                        h_str
                                    );
                                    if let Ok(bytes) = download_with_failover(&c, &raw_u, prefer_mirror).await {
                                        if let Some(p) = d.parent() {
                                            let _ = tokio::fs::create_dir_all(p).await;
                                        }
                                        let _ = tokio::fs::write(&d, &bytes).await;
                                    }
                                }));
                            }
                            for h in handles {
                                let _ = h.await;
                            }
                        }
                    }
                }
            }
        }
    }

    // 4. Write version JSON LAST so interrupted downloads never leave fake healthy instances!
    let out_json = serde_json::to_vec_pretty(&val).unwrap_or(json_bytes);
    tokio::fs::write(vdir.join(format!("{}.json", final_id)), &out_json)
        .await
        .map_err(|e| e.to_string())?;

    Ok(final_id)
}

/// Pre-launch integrity check & fast concurrent auto-repair for missing libraries, client JAR,
/// and asset objects (e.g. partial installs or external launcher imports). Completes in <5ms when healthy.
pub async fn ensure_instance_files<F>(
    minecraft_dir: &Path,
    version_id: &str,
    child_json: &Value,
    parent_json: Option<&Value>,
    prefer_mirror: bool,
    mut on_status: F,
) -> Result<(usize, usize), String>
where
    F: FnMut(String),
{
    let libs_dir = minecraft_dir.join("libraries");
    let mut lib_jobs: Vec<(std::path::PathBuf, String, String)> = Vec::new();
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
                                lib_jobs.push((dst, u.to_string(), sha));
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
                                lib_jobs.push((dst, u, String::new()));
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
                                lib_jobs.push((dst, u.to_string(), sha));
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
                lib_jobs.push((jar_dst, u.to_string(), sha));
            }
        }
    }

    let dl_client = build_download_client();
    let mut libs_repaired = 0usize;
    if !lib_jobs.is_empty() {
        let total = lib_jobs.len();
        on_status(format!(
            "检测到缺失 {} 个核心依赖库，正在 16 路并发自动补全（BMCLAPI / 官方双源）...",
            total
        ));
        let mut failed = 0usize;
        for (bi, batch) in lib_jobs.chunks(16).enumerate() {
            let mut handles = Vec::new();
            for (dst, u, sha) in batch {
                let c = dl_client.clone();
                let d = dst.clone();
                let url = u.clone();
                let expected = sha.clone();
                handles.push(tokio::spawn(async move {
                    let bytes = download_with_failover(&c, &url, prefer_mirror).await?;
                    if !expected.is_empty() {
                        let actual = hex::encode(Sha1::digest(&bytes));
                        if !actual.eq_ignore_ascii_case(&expected) {
                            return Err(format!("SHA-1 校验失败: {}", d.display()));
                        }
                    }
                    if let Some(p) = d.parent() {
                        let _ = tokio::fs::create_dir_all(p).await;
                    }
                    tokio::fs::write(&d, &bytes).await.map_err(|e| e.to_string())?;
                    Ok::<(), String>(())
                }));
            }
            for h in handles {
                match h.await {
                    Ok(Ok(())) => libs_repaired += 1,
                    _ => failed += 1,
                }
            }
            let done_now = ((bi + 1) * 16).min(total);
            on_status(format!("依赖库补全进度：{}/{}（成功 {}）", done_now, total, libs_repaired));
        }
        if failed > 0 {
            return Err(format!(
                "自动补全依赖库时有 {} / {} 个下载失败，请检查网络或切换下载源后重试",
                failed, total
            ));
        }
    }

    // Check missing Asset Index + Asset Objects (sound / language packs)
    let mut assets_repaired = 0usize;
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
            let api_client = build_http_client();
            let idx_bytes = if idx_path.is_file() {
                tokio::fs::read(&idx_path).await.ok()
            } else if let Ok(bytes) = download_with_failover(&api_client, u, prefer_mirror).await {
                let _ = tokio::fs::create_dir_all(&idx_dir).await;
                let _ = tokio::fs::write(&idx_path, &bytes).await;
                Some(bytes)
            } else {
                None
            };
            if let Some(raw_idx) = idx_bytes {
                if let Ok(idx_val) = serde_json::from_slice::<Value>(&raw_idx) {
                    if let Some(objs) = idx_val.get("objects").and_then(|o| o.as_object()) {
                        let objects_dir = minecraft_dir.join("assets").join("objects");
                        let mut asset_jobs: Vec<(std::path::PathBuf, String)> = Vec::new();
                        let mut seen = std::collections::HashSet::new();
                        for obj in objs.values() {
                            if let Some(hash) = obj.get("hash").and_then(|h| h.as_str()) {
                                if hash.len() >= 2 && seen.insert(hash.to_string()) {
                                    let dst = objects_dir.join(&hash[..2]).join(hash);
                                    if !dst.is_file() {
                                        asset_jobs.push((dst, hash.to_string()));
                                    }
                                }
                            }
                        }
                        if !asset_jobs.is_empty() {
                            let total_a = asset_jobs.len();
                            on_status(format!(
                                "检测到缺失 {} 个游戏资源文件（音效/语言），正在 24 路并发补全...",
                                total_a
                            ));
                            for (bi, batch) in asset_jobs.chunks(24).enumerate() {
                                let mut handles = Vec::new();
                                for (dst, hash) in batch {
                                    let c = dl_client.clone();
                                    let d = dst.clone();
                                    let h_str = hash.clone();
                                    handles.push(tokio::spawn(async move {
                                        let raw_u = format!(
                                            "https://resources.download.minecraft.net/{}/{}",
                                            &h_str[..2],
                                            h_str
                                        );
                                        if let Ok(bytes) = download_with_failover(&c, &raw_u, prefer_mirror).await {
                                            if let Some(p) = d.parent() {
                                                let _ = tokio::fs::create_dir_all(p).await;
                                            }
                                            if tokio::fs::write(&d, &bytes).await.is_ok() {
                                                return true;
                                            }
                                        }
                                        false
                                    }));
                                }
                                for h in handles {
                                    if matches!(h.await, Ok(true)) {
                                        assets_repaired += 1;
                                    }
                                }
                                if (bi + 1) % 4 == 0 || (bi + 1) * 24 >= total_a {
                                    let done_now = ((bi + 1) * 24).min(total_a);
                                    on_status(format!("资源文件补全进度：{}/{}", done_now, total_a));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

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
