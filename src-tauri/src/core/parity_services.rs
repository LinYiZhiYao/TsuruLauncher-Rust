use crate::core::auth::Account;
use crate::core::config::tsuru_appdata_dir;
use crate::core::dl_cancel::{CancelSignal, CANCELLED_ERR};
use crate::core::dpapi;
use crate::core::modrinth::{build_download_client, build_http_client};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha1::{Digest, Sha1};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize)]
pub struct MinecraftNewsItem {
    pub title: String,
    pub category: String,
    pub date: String,
    pub text: String,
    pub read_more_url: String,
}

/// Fetches official Minecraft news from Mojang launchercontent API (1:1 with MainViewModel.RefreshNews).
pub async fn fetch_minecraft_news() -> Vec<MinecraftNewsItem> {
    let client = build_http_client();
    let resp = client
        .get("https://launchercontent.mojang.com/news.json")
        .send()
        .await;
    let Ok(r) = resp else { return Vec::new() };
    if !r.status().is_success() {
        return Vec::new();
    }
    let Ok(root) = r.json::<Value>().await else {
        return Vec::new();
    };
    root.get("entries")
        .and_then(|e| e.as_array())
        .map(|arr| {
            arr.iter()
                .filter(|item| {
                    item.get("category")
                        .and_then(|c| c.as_str())
                        .map(|c| c.contains("Java") || c.contains("Minecraft"))
                        .unwrap_or(true)
                })
                .take(6)
                .map(|item| MinecraftNewsItem {
                    title: item.get("title").and_then(|s| s.as_str()).unwrap_or("Minecraft 更新").to_string(),
                    category: item.get("category").and_then(|s| s.as_str()).unwrap_or("Java Edition").to_string(),
                    date: item.get("date").and_then(|s| s.as_str()).unwrap_or("").to_string(),
                    text: item.get("text").and_then(|s| s.as_str()).unwrap_or("").to_string(),
                    read_more_url: item
                        .get("readMoreLink")
                        .and_then(|s| s.as_str())
                        .unwrap_or("https://www.minecraft.net")
                        .to_string(),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Uploads a PNG skin directly to the active Microsoft account via Mojang Services API!
/// Uses standard RFC 7578 multipart/form-data (no extra reqwest feature needed).
pub async fn upload_skin_to_mojang(
    access_token: &str,
    png_bytes: Vec<u8>,
    slim: bool,
) -> Result<String, String> {
    if access_token.trim().is_empty() || access_token == "0" {
        return Err("当前不是已登录的微软正版账号（或令牌为空），仅本地预览生效".into());
    }
    let variant = if slim { "slim" } else { "classic" };
    let boundary = "----TsuruLauncherRSSkinBoundary9f8a7b";
    let mut body: Vec<u8> = Vec::with_capacity(png_bytes.len() + 512);
    body.extend_from_slice(
        format!(
            "--{b}\r\nContent-Disposition: form-data; name=\"variant\"\r\n\r\n{v}\r\n\
             --{b}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"skin.png\"\r\n\
             Content-Type: image/png\r\n\r\n",
            b = boundary,
            v = variant
        )
        .as_bytes(),
    );
    body.extend_from_slice(&png_bytes);
    body.extend_from_slice(format!("\r\n--{}--\r\n", boundary).as_bytes());

    let client = build_http_client();
    let resp = client
        .post("https://api.minecraftservices.com/minecraft/profile/skins")
        .bearer_auth(access_token)
        .header(
            "Content-Type",
            format!("multipart/form-data; boundary={}", boundary),
        )
        .body(body)
        .send()
        .await
        .map_err(|e| format!("上传皮肤网络错误: {}", e))?;

    let st = resp.status();
    if st.is_success() {
        Ok(format!("已成功应用到正版账号（模型：{}）", if slim { "Slim 纤细" } else { "Classic 经典" }))
    } else {
        let txt = resp.text().await.unwrap_or_default();
        Err(format!("Mojang 返回 HTTP {}（可能令牌已过期，请重新登录正版账号）: {}", st.as_u16(), &txt.chars().take(120).collect::<String>()))
    }
}

/// Masks tokens and uploads launch logs to https://api.mclo.gs/1/log (1:1 with LaunchLogWindow.UploadMcloGs_Click).
pub async fn upload_log_to_mclogs(lines: &[String]) -> Result<String, String> {
    if lines.is_empty() {
        return Err("日志为空，无法上传".into());
    }
    let sanitized = lines
        .iter()
        .map(|l| {
            let mut out = l.clone();
            if let Some(pos) = out.find("--accessToken ") {
                let prefix = &out[..pos + 14];
                let rest = &out[pos + 14..];
                let after = rest.find(' ').map(|i| &rest[i..]).unwrap_or("");
                out = format!("{}***{}", prefix, after);
            }
            out
        })
        .collect::<Vec<_>>()
        .join("\n");

    let client = build_http_client();
    let resp = client
        .post("https://api.mclo.gs/1/log")
        .form(&[("content", sanitized.as_str())])
        .send()
        .await
        .map_err(|e| format!("上传 mclo.gs 失败: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!("mclo.gs 返回 HTTP {}", resp.status().as_u16()));
    }
    let v: Value = resp.json().await.map_err(|e| e.to_string())?;
    v.get("url")
        .and_then(|s| s.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| "mclo.gs 未返回分享链接".into())
}

/// Tests connectivity to a Yggdrasil external login server and parses server name (1:1 with SettingsPage.TestYggdrasilServer_Click).
pub async fn test_yggdrasil_server(raw_url: &str) -> Result<String, String> {
    let mut url = raw_url.trim().to_string();
    if url.is_empty() {
        return Err("请先输入外置服务器 API Root 地址".into());
    }
    if !url.starts_with("http://") && !url.starts_with("https://") {
        url = format!("https://{}", url);
    }
    let client = build_http_client();
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("连接失败: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!("服务器返回 HTTP {}", resp.status().as_u16()));
    }
    let v: Value = resp.json().await.map_err(|_| "响应不是有效的 Yggdrasil JSON 元数据".to_string())?;
    let name = v
        .get("meta")
        .and_then(|m| m.get("serverName"))
        .and_then(|s| s.as_str())
        .unwrap_or("Yggdrasil 皮肤站");
    Ok(format!("连接成功！服务器：{}", name))
}

#[derive(Debug, Clone)]
pub struct JavaDlProgress {
    pub stage: String,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub speed_kbps: f64,
    pub percent: f64,
}

fn parse_tuna_latest_jre_zip(html: &str) -> Option<String> {
    let mut found: Vec<String> = Vec::new();
    let mut rest = html;
    while let Some(idx) = rest.find("href=\"") {
        rest = &rest[idx + 6..];
        let Some(end) = rest.find('"') else { break };
        let href = &rest[..end];
        let low = href.to_ascii_lowercase();
        if low.ends_with(".zip") && low.contains("hotspot") && !href.contains("..") && !href.contains('/') {
            found.push(href.to_string());
        }
        rest = &rest[end + 1..];
    }
    found.sort();
    found.pop()
}

/// Downloads and extracts Adoptium Temurin OpenJDK JRE (8 / 17 / 21 / 25) into `%APPDATA%\TsuruLauncher\runtime\jre-<major>`
/// with Tsinghua TUNA CN mirror priority + Adoptium/gh-proxy failover, instant cancellation, and byte-level streaming + unzip progress!
pub async fn download_adoptium_java_streamed<F>(
    major: u32,
    prefer_mirror: bool,
    cancel: Arc<CancelSignal>,
    on_progress: F,
) -> Result<PathBuf, String>
where
    F: Fn(JavaDlProgress) + Send + Sync + 'static,
{
    cancel.check()?;
    let cb = Arc::new(on_progress);
    cb(JavaDlProgress {
        stage: format!("正在解析 Adoptium JRE {} 最快镜像源...", major),
        downloaded_bytes: 0,
        total_bytes: 0,
        speed_kbps: 0.0,
        percent: 2.0,
    });

    let api_client = build_http_client();
    let dl_client = reqwest::Client::builder()
        .user_agent("TsuruLauncher-Rust/2.0.3")
        .connect_timeout(std::time::Duration::from_secs(12))
        .timeout(std::time::Duration::from_secs(300))
        .build()
        .unwrap_or_else(|_| build_download_client());

    // Build candidate list: (label, url)
    let mut candidates: Vec<(String, String)> = Vec::new();

    // 1. Tsinghua TUNA mirror (gigabit speed in China!)
    if prefer_mirror {
        cancel.check()?;
        let tuna_dir = format!(
            "https://mirrors.tuna.tsinghua.edu.cn/Adoptium/{}/jre/x64/windows/",
            major
        );
        let tuna_res = tokio::select! {
            _ = cancel.cancelled() => return Err(CANCELLED_ERR.into()),
            r = api_client.get(&tuna_dir).send() => r,
        };
        if let Ok(resp) = tuna_res {
            if resp.status().is_success() {
                let text_res = tokio::select! {
                    _ = cancel.cancelled() => return Err(CANCELLED_ERR.into()),
                    t = resp.text() => t,
                };
                if let Ok(html) = text_res {
                    if let Some(zip_name) = parse_tuna_latest_jre_zip(&html) {
                        candidates.push(("清华 TUNA 镜像".into(), format!("{}{}", tuna_dir, zip_name)));
                    }
                }
            }
        }
    }

    // 2. Adoptium official metadata API (+ gh-proxy CN fallback)
    cancel.check()?;
    let meta_url = format!(
        "https://api.adoptium.net/v3/assets/latest/{}/hotspot?architecture=x64&image_type=jre&os=windows",
        major
    );
    let meta_res = tokio::select! {
        _ = cancel.cancelled() => return Err(CANCELLED_ERR.into()),
        r = api_client.get(&meta_url).send() => r,
    };
    if let Ok(resp) = meta_res {
        if resp.status().is_success() {
            let json_res = tokio::select! {
                _ = cancel.cancelled() => return Err(CANCELLED_ERR.into()),
                j = resp.json::<Vec<Value>>() => j,
            };
            if let Ok(arr) = json_res {
                if let Some(link) = arr
                    .first()
                    .and_then(|x| x.get("binary"))
                    .and_then(|b| b.get("package"))
                    .and_then(|p| p.get("link"))
                    .and_then(|s| s.as_str())
                {
                    if prefer_mirror && link.contains("github.com/") {
                        candidates.push(("gh-proxy 加速镜像".into(), format!("https://gh-proxy.com/{}", link)));
                    }
                    candidates.push(("Adoptium 官方源".into(), link.to_string()));
                }
            }
        }
    }
    candidates.push((
        "Adoptium 官方直链".into(),
        format!(
            "https://api.adoptium.net/v3/binary/latest/{}/ga/windows/x64/jre/hotspot/normal/eclipse",
            major
        ),
    ));

    let mut bytes_opt: Option<Vec<u8>> = None;
    let mut last_err = String::new();
    for (src_label, url) in &candidates {
        cancel.check()?;
        cb(JavaDlProgress {
            stage: format!("正在从 {} 下载 JRE {}...", src_label, major),
            downloaded_bytes: 0,
            total_bytes: 0,
            speed_kbps: 0.0,
            percent: 5.0,
        });
        let send_res = tokio::select! {
            _ = cancel.cancelled() => return Err(CANCELLED_ERR.into()),
            r = dl_client.get(url).send() => r,
        };
        match send_res {
            Ok(mut resp) if resp.status().is_success() => {
                let total = resp.content_length().unwrap_or(0);
                let mut data = Vec::with_capacity(total.min(96 * 1024 * 1024) as usize);
                let start = std::time::Instant::now();
                let mut last_emit = std::time::Instant::now();
                let mut ok = true;
                loop {
                    let next_chunk = tokio::select! {
                        _ = cancel.cancelled() => return Err(CANCELLED_ERR.into()),
                        c = resp.chunk() => c,
                    };
                    match next_chunk {
                        Ok(Some(chunk)) => {
                            data.extend_from_slice(&chunk);
                            if data.len() > 256 * 1024 * 1024 {
                                ok = false;
                                last_err = "安装包体积超出安全上限".into();
                                break;
                            }
                            if last_emit.elapsed() >= std::time::Duration::from_millis(100) {
                                last_emit = std::time::Instant::now();
                                let elapsed = start.elapsed().as_secs_f64().max(0.05);
                                let speed_kbps = (data.len() as f64 / 1024.0) / elapsed;
                                let pct = if total > 0 {
                                    5.0 + (data.len() as f64 / total as f64) * 81.0
                                } else {
                                    (5.0 + (data.len() as f64 / (50.0 * 1024.0 * 1024.0)) * 75.0).min(82.0)
                                };
                                cb(JavaDlProgress {
                                    stage: format!("正从 {} 下载 JRE {}...", src_label, major),
                                    downloaded_bytes: data.len() as u64,
                                    total_bytes: total,
                                    speed_kbps,
                                    percent: pct.min(86.0),
                                });
                            }
                        }
                        Ok(None) => break,
                        Err(e) => {
                            ok = false;
                            last_err = format!("流式下载中断: {}", e);
                            break;
                        }
                    }
                }
                let size_ok = total == 0 || data.len() as u64 == total;
                if ok && size_ok && data.len() > 5_000_000 {
                    let final_len = data.len() as u64;
                    let elapsed = start.elapsed().as_secs_f64().max(0.05);
                    cb(JavaDlProgress {
                        stage: format!("下载完成，准备解压 JRE {}...", major),
                        downloaded_bytes: final_len,
                        total_bytes: total.max(final_len),
                        speed_kbps: (final_len as f64 / 1024.0) / elapsed,
                        percent: 87.0,
                    });
                    bytes_opt = Some(data);
                    break;
                } else if ok && !size_ok {
                    last_err = format!("文件不完整 ({} / {} bytes)", data.len(), total);
                } else if ok {
                    last_err = format!("下载内容过小 ({} bytes)", data.len());
                }
            }
            Ok(resp) => last_err = format!("HTTP {}", resp.status().as_u16()),
            Err(e) => last_err = e.to_string(),
        }
    }
    cancel.check()?;
    let bytes = bytes_opt.ok_or_else(|| format!("下载 Adoptium JRE {} 失败: {}", major, last_err))?;
    let total_zip_bytes = bytes.len() as u64;

    let runtime_parent = tsuru_appdata_dir().join("runtime");
    let runtime_root = runtime_parent.join(format!("jre-{}", major));
    let staging_root = runtime_parent.join(format!("jre-{}.staging", major));
    let cb_unzip = Arc::clone(&cb);
    let cancel_unzip = Arc::clone(&cancel);
    tokio::task::spawn_blocking(move || -> Result<PathBuf, String> {
        let cursor = std::io::Cursor::new(bytes);
        let mut archive = zip::ZipArchive::new(cursor).map_err(|e| format!("解压 JDK ZIP 失败: {}", e))?;
        let entry_count = archive.len();
        let total_entries = entry_count.max(1);
        let _ = fs::remove_dir_all(&staging_root);
        fs::create_dir_all(&staging_root).map_err(|e| e.to_string())?;
        for i in 0..entry_count {
            if cancel_unzip.is_cancelled() {
                let _ = fs::remove_dir_all(&staging_root);
                return Err(CANCELLED_ERR.into());
            }
            {
                let mut entry = archive.by_index(i).map_err(|e| {
                    let _ = fs::remove_dir_all(&staging_root);
                    e.to_string()
                })?;
                let name = entry.name().to_string();
                if name.contains("..") {
                    continue;
                }
                let out_path = staging_root.join(name.replace('/', std::path::MAIN_SEPARATOR_STR));
                if entry.is_dir() {
                    let _ = fs::create_dir_all(&out_path);
                } else {
                    if let Some(p) = out_path.parent() {
                        let _ = fs::create_dir_all(p);
                    }
                    if let Ok(mut f) = fs::File::create(&out_path) {
                        let _ = std::io::copy(&mut entry, &mut f);
                    }
                }
            }
            if i % 24 == 0 || i + 1 == entry_count {
                let pct = 87.0 + ((i + 1) as f64 / total_entries as f64) * 12.0;
                cb_unzip(JavaDlProgress {
                    stage: format!("正在解压 Adoptium JRE {} ({}/{})...", major, i + 1, total_entries),
                    downloaded_bytes: total_zip_bytes,
                    total_bytes: total_zip_bytes,
                    speed_kbps: 0.0,
                    percent: pct.min(99.0),
                });
            }
        }
        if cancel_unzip.is_cancelled() {
            let _ = fs::remove_dir_all(&staging_root);
            return Err(CANCELLED_ERR.into());
        }
        // Locate `bin/javaw.exe` inside staging before atomically replacing target
        let mut rel_javaw: Option<PathBuf> = None;
        for entry in WalkDir::new(&staging_root).max_depth(3).into_iter().flatten() {
            if entry.file_type().is_file()
                && entry
                    .file_name()
                    .to_str()
                    .map(|n| n.eq_ignore_ascii_case("javaw.exe"))
                    .unwrap_or(false)
            {
                if let Ok(rel) = entry.path().strip_prefix(&staging_root) {
                    rel_javaw = Some(rel.to_path_buf());
                    break;
                }
            }
        }
        let Some(rel) = rel_javaw else {
            let _ = fs::remove_dir_all(&staging_root);
            return Err("解压完成但未找到 bin\\javaw.exe".into());
        };
        let _ = fs::remove_dir_all(&runtime_root);
        fs::rename(&staging_root, &runtime_root).map_err(|e| {
            let _ = fs::remove_dir_all(&staging_root);
            format!("替换目标 JRE 目录失败（可能有游戏正占用旧版本）: {}", e)
        })?;
        let final_javaw = runtime_root.join(rel);
        cb_unzip(JavaDlProgress {
            stage: format!("Adoptium JRE {} 安装完成", major),
            downloaded_bytes: total_zip_bytes,
            total_bytes: total_zip_bytes,
            speed_kbps: 0.0,
            percent: 100.0,
        });
        Ok(final_javaw)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Checks Modrinth SHA-1 hashes for all mods in `mods_dir` and updates outdated ones!
pub async fn check_and_update_mods(
    mods_dir: &Path,
    mc_version: &str,
    loader: &str,
    prefer_mcim: bool,
) -> Result<(usize, usize), String> {
    if !mods_dir.is_dir() {
        return Ok((0, 0));
    }
    let mut hash_to_path: HashMap<String, PathBuf> = HashMap::new();
    if let Ok(rd) = fs::read_dir(mods_dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_file()
                && p.extension()
                    .and_then(|x| x.to_str())
                    .map(|x| x.eq_ignore_ascii_case("jar"))
                    .unwrap_or(false)
            {
                if let Ok(bytes) = fs::read(&p) {
                    let digest = hex::encode(Sha1::digest(&bytes));
                    hash_to_path.insert(digest, p);
                }
            }
        }
    }
    if hash_to_path.is_empty() {
        return Ok((0, 0));
    }

    let hashes: Vec<String> = hash_to_path.keys().cloned().collect();
    let total = hashes.len();
    let loader_slug = match loader.to_ascii_lowercase().as_str() {
        "fabric" => "fabric",
        "forge" => "forge",
        "neoforge" => "neoforge",
        "quilt" => "quilt",
        _ => return Err("当前为原版实例，不支持自动检查模组更新".into()),
    };

    let payload = json!({
        "hashes": hashes,
        "algorithm": "sha1",
        "loaders": [loader_slug],
        "game_versions": [mc_version],
    });

    let client = build_http_client();
    let dl_client = build_download_client();
    let bases = if prefer_mcim {
        ["https://mod.mcimirror.top/modrinth/v2", "https://api.modrinth.com/v2"]
    } else {
        ["https://api.modrinth.com/v2", "https://mod.mcimirror.top/modrinth/v2"]
    };

    let mut resp_json: Option<Value> = None;
    for base in bases {
        let url = format!("{}/version_files/update", base);
        if let Ok(r) = client.post(&url).json(&payload).send().await {
            if r.status().is_success() {
                if let Ok(v) = r.json::<Value>().await {
                    resp_json = Some(v);
                    break;
                }
            }
        }
    }

    let Some(map) = resp_json.and_then(|v| v.as_object().cloned()) else {
        return Err("连接 Modrinth 批量检查更新接口失败".into());
    };

    let mut updated = 0usize;
    for (old_hash, ver_obj) in map {
        let Some(old_path) = hash_to_path.get(&old_hash) else { continue };
        let Some(files) = ver_obj.get("files").and_then(|f| f.as_array()) else { continue };
        let primary = files
            .iter()
            .find(|f| f.get("primary").and_then(|b| b.as_bool()).unwrap_or(false))
            .or_else(|| files.first());
        let Some(pf) = primary else { continue };
        let new_hash = pf.get("hashes").and_then(|h| h.get("sha1")).and_then(|s| s.as_str()).unwrap_or("");
        if new_hash.eq_ignore_ascii_case(&old_hash) || new_hash.is_empty() {
            continue;
        }
        let Some(url) = pf.get("url").and_then(|s| s.as_str()) else { continue };
        let Some(fname) = pf.get("filename").and_then(|s| s.as_str()) else { continue };
        let safe_fname = Path::new(fname)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("mod.jar");
        let mcim_url = url.replace("https://cdn.modrinth.com", "https://mod.mcimirror.top");
        let dl_urls = if prefer_mcim && mcim_url != url {
            vec![mcim_url, url.to_string()]
        } else if mcim_url != url {
            vec![url.to_string(), mcim_url]
        } else {
            vec![url.to_string()]
        };

        let mut downloaded: Option<Vec<u8>> = None;
        for u in dl_urls {
            if let Ok(r) = dl_client.get(&u).send().await {
                if r.status().is_success() {
                    if let Ok(b) = r.bytes().await {
                        let got_sha1 = hex::encode(Sha1::digest(&b));
                        if got_sha1.eq_ignore_ascii_case(new_hash) {
                            downloaded = Some(b.to_vec());
                            break;
                        }
                    }
                }
            }
        }
        let Some(bytes) = downloaded else { continue };

        // Backup old mod into `mods/.backup/` before atomic replace!
        let backup_dir = mods_dir.join(".backup");
        let _ = tokio::fs::create_dir_all(&backup_dir).await;
        if let Some(old_name) = old_path.file_name() {
            let _ = tokio::fs::copy(old_path, backup_dir.join(old_name)).await;
        }
        let new_path = mods_dir.join(safe_fname);
        let tmp_path = mods_dir.join(format!("{}.new", safe_fname));
        if tokio::fs::write(&tmp_path, &bytes).await.is_ok() {
            if tokio::fs::rename(&tmp_path, &new_path).await.is_ok() {
                if new_path != *old_path {
                    let _ = tokio::fs::remove_file(old_path).await;
                }
                updated += 1;
            }
        }
    }

    Ok((total, updated))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModUpdateCandidate {
    pub old_path: String,
    pub old_filename: String,
    pub display_name: String,
    pub current_version: String,
    pub new_version: String,
    pub new_filename: String,
    pub download_url: String,
    pub expected_sha1: String,
    pub file_size_kb: u64,
    pub changelog: String,
    pub project_id: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ModUpdatePreviewReport {
    pub checked_count: usize,
    pub updates: Vec<ModUpdateCandidate>,
}

/// Queries Modrinth / MCIM `/version_files/update` and returns an interactive preview list WITHOUT modifying disk.
pub async fn preview_mod_updates(
    mods_dir: &Path,
    mc_version: &str,
    loader: &str,
    prefer_mcim: bool,
) -> Result<ModUpdatePreviewReport, String> {
    if !mods_dir.is_dir() {
        return Ok(ModUpdatePreviewReport {
            checked_count: 0,
            updates: Vec::new(),
        });
    }
    let meta_map: HashMap<String, (String, String)> = crate::core::mods::scan_mods_dir(mods_dir)
        .into_iter()
        .map(|m| (m.file_name.to_ascii_lowercase(), (m.display_name, m.version)))
        .collect();

    let mut hash_to_path: HashMap<String, PathBuf> = HashMap::new();
    if let Ok(rd) = fs::read_dir(mods_dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_file()
                && p.extension()
                    .and_then(|x| x.to_str())
                    .map(|x| x.eq_ignore_ascii_case("jar"))
                    .unwrap_or(false)
            {
                if let Ok(bytes) = fs::read(&p) {
                    let digest = hex::encode(Sha1::digest(&bytes));
                    hash_to_path.insert(digest, p);
                }
            }
        }
    }
    if hash_to_path.is_empty() {
        return Ok(ModUpdatePreviewReport {
            checked_count: 0,
            updates: Vec::new(),
        });
    }

    let hashes: Vec<String> = hash_to_path.keys().cloned().collect();
    let total = hashes.len();
    let loader_slug = match loader.to_ascii_lowercase().as_str() {
        "fabric" => "fabric",
        "forge" => "forge",
        "neoforge" => "neoforge",
        "quilt" => "quilt",
        _ => return Err("当前为原版实例，不支持自动检查模组更新".into()),
    };

    let payload = json!({
        "hashes": hashes,
        "algorithm": "sha1",
        "loaders": [loader_slug],
        "game_versions": [mc_version],
    });
    let client = build_http_client();
    let bases = if prefer_mcim {
        ["https://mod.mcimirror.top/modrinth/v2", "https://api.modrinth.com/v2"]
    } else {
        ["https://api.modrinth.com/v2", "https://mod.mcimirror.top/modrinth/v2"]
    };

    let mut resp_json: Option<Value> = None;
    for base in bases {
        let url = format!("{}/version_files/update", base);
        if let Ok(r) = client.post(&url).json(&payload).send().await {
            if r.status().is_success() {
                if let Ok(v) = r.json::<Value>().await {
                    resp_json = Some(v);
                    break;
                }
            }
        }
    }
    let Some(map) = resp_json.and_then(|v| v.as_object().cloned()) else {
        return Err("连接 Modrinth 批量检查更新接口失败".into());
    };

    let mut updates: Vec<ModUpdateCandidate> = Vec::new();
    for (old_hash, ver_obj) in map {
        let Some(old_path) = hash_to_path.get(&old_hash) else { continue };
        let Some(files) = ver_obj.get("files").and_then(|f| f.as_array()) else { continue };
        let primary = files
            .iter()
            .find(|f| f.get("primary").and_then(|b| b.as_bool()).unwrap_or(false))
            .or_else(|| files.first());
        let Some(pf) = primary else { continue };
        let new_hash = pf
            .get("hashes")
            .and_then(|h| h.get("sha1"))
            .and_then(|s| s.as_str())
            .unwrap_or("");
        if new_hash.eq_ignore_ascii_case(&old_hash) || new_hash.is_empty() {
            continue;
        }
        let Some(url) = pf.get("url").and_then(|s| s.as_str()) else { continue };
        let Some(fname) = pf.get("filename").and_then(|s| s.as_str()) else { continue };
        let safe_fname = Path::new(fname)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("mod.jar")
            .to_string();
        let old_fname = old_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        let (disp_name, cur_ver) = meta_map
            .get(&old_fname.to_ascii_lowercase())
            .cloned()
            .unwrap_or_else(|| (old_fname.clone(), String::new()));
        let new_ver = ver_obj
            .get("version_number")
            .and_then(|s| s.as_str())
            .or_else(|| ver_obj.get("name").and_then(|s| s.as_str()))
            .unwrap_or("latest")
            .to_string();
        let raw_changelog = ver_obj
            .get("changelog")
            .and_then(|s| s.as_str())
            .unwrap_or("")
            .trim();
        let changelog: String = raw_changelog.chars().take(280).collect();
        let size_kb = pf.get("size").and_then(|v| v.as_u64()).unwrap_or(0) / 1024;
        let project_id = ver_obj
            .get("project_id")
            .and_then(|s| s.as_str())
            .unwrap_or("")
            .to_string();

        updates.push(ModUpdateCandidate {
            old_path: old_path.to_string_lossy().to_string(),
            old_filename: old_fname,
            display_name: disp_name,
            current_version: cur_ver,
            new_version: new_ver,
            new_filename: safe_fname,
            download_url: url.to_string(),
            expected_sha1: new_hash.to_string(),
            file_size_kb: size_kb,
            changelog,
            project_id,
        });
    }
    updates.sort_by(|a, b| a.display_name.to_ascii_lowercase().cmp(&b.display_name.to_ascii_lowercase()));
    Ok(ModUpdatePreviewReport {
        checked_count: total,
        updates,
    })
}

/// Applies user-selected Mod updates with SHA-1 verification and automatic backup in `mods/.backup/`.
pub async fn apply_selected_mod_updates(
    mods_dir: &Path,
    items: Vec<ModUpdateCandidate>,
    prefer_mcim: bool,
) -> Result<(usize, usize), String> {
    let dl_client = build_download_client();
    let backup_dir = mods_dir.join(".backup");
    let _ = tokio::fs::create_dir_all(&backup_dir).await;
    let mut ok = 0usize;
    let mut failed = 0usize;

    for it in items {
        let safe_fname = Path::new(&it.new_filename)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("mod.jar");
        let mcim_url = it.download_url.replace("https://cdn.modrinth.com", "https://mod.mcimirror.top");
        let dl_urls = if prefer_mcim && mcim_url != it.download_url {
            vec![mcim_url, it.download_url.clone()]
        } else if mcim_url != it.download_url {
            vec![it.download_url.clone(), mcim_url]
        } else {
            vec![it.download_url.clone()]
        };

        let mut downloaded: Option<Vec<u8>> = None;
        for u in dl_urls {
            if let Ok(r) = dl_client.get(&u).send().await {
                if r.status().is_success() {
                    if let Ok(b) = r.bytes().await {
                        let got_sha1 = hex::encode(Sha1::digest(&b));
                        if it.expected_sha1.is_empty() || got_sha1.eq_ignore_ascii_case(&it.expected_sha1) {
                            downloaded = Some(b.to_vec());
                            break;
                        }
                    }
                }
            }
        }
        let Some(bytes) = downloaded else {
            failed += 1;
            continue;
        };

        let old_path = PathBuf::from(&it.old_path);
        if old_path.is_file() {
            if let Some(old_name) = old_path.file_name() {
                let _ = tokio::fs::copy(&old_path, backup_dir.join(old_name)).await;
            }
        }
        let new_path = mods_dir.join(safe_fname);
        let tmp_path = mods_dir.join(format!("{}.new", safe_fname));
        if tokio::fs::write(&tmp_path, &bytes).await.is_ok()
            && tokio::fs::rename(&tmp_path, &new_path).await.is_ok()
        {
            if new_path != old_path && old_path.is_file() {
                let _ = tokio::fs::remove_file(&old_path).await;
            }
            ok += 1;
        } else {
            let _ = tokio::fs::remove_file(&tmp_path).await;
            failed += 1;
        }
    }
    Ok((ok, failed))
}

/// Exports an instance into a standard `.mrpack` Modrinth modpack archive!
pub fn export_instance_mrpack(
    inst_dir: &Path,
    inst_id: &str,
    mc_ver: &str,
    loader: &str,
    loader_version: &str,
    out_path: &Path,
) -> Result<usize, String> {
    let file = fs::File::create(out_path).map_err(|e| format!("无法创建导出文件: {}", e))?;
    let mut zip = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    let mut deps = serde_json::Map::new();
    deps.insert("minecraft".into(), json!(mc_ver));
    if !loader_version.trim().is_empty() {
        let key = match loader.to_ascii_lowercase().as_str() {
            "fabric" => Some("fabric-loader"),
            "quilt" => Some("quilt-loader"),
            "forge" => Some("forge"),
            "neoforge" => Some("neoforge"),
            _ => None,
        };
        if let Some(k) = key {
            deps.insert(k.into(), json!(loader_version.trim()));
        }
    }

    let index = json!({
        "formatVersion": 1,
        "game": "minecraft",
        "versionId": "1.0.0",
        "name": inst_id,
        "summary": "Exported by Tsuru Launcher RS",
        "files": [],
        "dependencies": deps,
    });
    zip.start_file("modrinth.index.json", opts).map_err(|e| e.to_string())?;
    zip.write_all(serde_json::to_string_pretty(&index).unwrap_or_default().as_bytes())
        .map_err(|e| e.to_string())?;

    let mut count = 0usize;
    for sub in ["mods", "config", "resourcepacks", "shaderpacks"] {
        let sub_dir = inst_dir.join(sub);
        if !sub_dir.is_dir() {
            continue;
        }
        for entry in WalkDir::new(&sub_dir).into_iter().flatten() {
            if !entry.file_type().is_file() {
                continue;
            }
            if let Ok(rel) = entry.path().strip_prefix(inst_dir) {
                let zip_name = format!("overrides/{}", rel.to_string_lossy().replace('\\', "/"));
                if zip.start_file(&zip_name, opts).is_ok() {
                    if let Ok(data) = fs::read(entry.path()) {
                        let _ = zip.write_all(&data);
                        count += 1;
                    }
                }
            }
        }
    }
    zip.finish().map_err(|e| e.to_string())?;
    Ok(count)
}

fn is_non_translatable_md_line(line: &str) -> bool {
    let t = line.trim();
    if t.is_empty() {
        return true;
    }
    if t.starts_with("<!--")
        || t.starts_with("<img")
        || t.starts_with("</")
        || t.starts_with("<center")
        || t.starts_with("<p")
        || t.starts_with("<br")
        || t.starts_with("![")
        || t.starts_with("[![")
        || t.starts_with("```")
        || t.starts_with("---")
        || t.starts_with("***")
        || t.starts_with("___")
    {
        return true;
    }
    // Pure URL line
    (t.starts_with("http://") || t.starts_with("https://")) && !t.contains(' ')
}

/// Translates English resource description to Simplified Chinese via chunked MyMemory calls,
/// preserving Markdown badges / HTML images / comments verbatim so URLs & syntax never get corrupted!
pub async fn translate_to_zh(text: &str) -> Result<String, String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err("简介为空".into());
    }
    let client = build_http_client();

    enum Segment {
        Passthrough(String),
        Translate(String),
    }

    let mut segments: Vec<Segment> = Vec::new();
    let mut current = String::new();
    let mut tx_chunks = 0usize;
    let mut in_code_fence = false;

    let flush_current = |cur: &mut String, segs: &mut Vec<Segment>, cnt: &mut usize| {
        if !cur.is_empty() {
            if *cnt < 6 {
                segs.push(Segment::Translate(std::mem::take(cur)));
                *cnt += 1;
            } else {
                segs.push(Segment::Passthrough(std::mem::take(cur)));
            }
        }
    };

    for line in trimmed.lines() {
        let lt = line.trim();
        if lt.starts_with("```") {
            flush_current(&mut current, &mut segments, &mut tx_chunks);
            in_code_fence = !in_code_fence;
            segments.push(Segment::Passthrough(line.to_string()));
            continue;
        }
        if in_code_fence || is_non_translatable_md_line(line) {
            flush_current(&mut current, &mut segments, &mut tx_chunks);
            segments.push(Segment::Passthrough(line.to_string()));
            continue;
        }
        if current.chars().count() + line.chars().count() > 420 && !current.is_empty() {
            flush_current(&mut current, &mut segments, &mut tx_chunks);
        }
        if !current.is_empty() {
            current.push('\n');
        }
        current.push_str(&line.chars().take(420).collect::<String>());
    }
    flush_current(&mut current, &mut segments, &mut tx_chunks);

    let mut out = Vec::with_capacity(segments.len());
    let mut any_translated = false;
    for seg in segments {
        match seg {
            Segment::Passthrough(raw) => out.push(raw),
            Segment::Translate(c) => {
                let resp = client
                    .get("https://api.mymemory.translated.net/get")
                    .query(&[("q", c.as_str()), ("langpair", "en|zh-CN")])
                    .send()
                    .await
                    .map_err(|e| format!("翻译请求失败: {}", e))?;
                if !resp.status().is_success() {
                    return Err(format!("翻译接口 HTTP {}", resp.status().as_u16()));
                }
                let v: Value = resp.json().await.map_err(|e| e.to_string())?;
                let translated = v
                    .get("responseData")
                    .and_then(|d| d.get("translatedText"))
                    .and_then(|s| s.as_str())
                    .unwrap_or("");
                if translated.contains("MYMEMORY WARNING") {
                    return Err("公共翻译额度已达上限，请稍后再试".into());
                }
                if !translated.is_empty() {
                    any_translated = true;
                    out.push(translated.to_string());
                } else {
                    out.push(c);
                }
            }
        }
    }
    if !any_translated && out.is_empty() {
        Err("翻译结果为空".into())
    } else {
        Ok(out.join("\n"))
    }
}

#[derive(Serialize, Deserialize)]
struct AccountsBackup {
    exported_at: String,
    accounts: Vec<Account>,
}

pub fn export_accounts_backup(accounts: &[Account], out_path: &Path) -> Result<usize, String> {
    // Strip live access tokens on export for user safety, keep username/uuid/kind/yggdrasil_server
    let safe_accounts: Vec<Account> = accounts
        .iter()
        .cloned()
        .map(|mut a| {
            a.access_token.clear();
            a.refresh_token.clear();
            a
        })
        .collect();
    let count = safe_accounts.len();
    let payload = AccountsBackup {
        exported_at: chrono::Local::now().to_rfc3339(),
        accounts: safe_accounts,
    };
    let json = serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?;
    fs::write(out_path, json).map_err(|e| e.to_string())?;
    Ok(count)
}

pub fn import_accounts_backup(in_path: &Path) -> Result<Vec<Account>, String> {
    let raw = fs::read_to_string(in_path).map_err(|e| e.to_string())?;
    let mut list = if let Ok(b) = serde_json::from_str::<AccountsBackup>(&raw) {
        b.accounts
    } else {
        serde_json::from_str::<Vec<Account>>(&raw).map_err(|e| format!("不是有效的账号备份 JSON: {}", e))?
    };
    for acc in &mut list {
        acc.access_token = dpapi::unprotect_token(&acc.access_token);
        acc.refresh_token = dpapi::unprotect_token(&acc.refresh_token);
        acc.client_token = dpapi::unprotect_token(&acc.client_token);
    }
    Ok(list)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tuna_index_parser_picks_latest_hotspot_zip() {
        let html = r#"
            <a href="../">../</a>
            <a href="OpenJDK25U-jre_x64_windows_hotspot_25.0.4_1.zip">old</a>
            <a href="OpenJDK25U-jre_x64_windows_hotspot_25.0.5.1_2.zip.sha256.txt">sha</a>
            <a href="OpenJDK25U-jre_x64_windows_hotspot_25.0.5.1_2.zip">new</a>
            <a href="OpenJDK25U-jre_x64_windows_hotspot_25.0.5.1_2.msi">msi</a>
        "#;
        assert_eq!(
            parse_tuna_latest_jre_zip(html).as_deref(),
            Some("OpenJDK25U-jre_x64_windows_hotspot_25.0.5.1_2.zip")
        );
    }
}
