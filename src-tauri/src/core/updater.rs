use crate::core::config::tsuru_local_cache_dir;
use crate::core::modrinth::{build_download_client, build_http_client};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use tauri::{Emitter, WebviewWindow};

#[derive(Debug, Clone, Serialize)]
pub struct UpdateProgressEvent {
    pub stage: String,
    pub percent: u8,
    pub downloaded_mb: f64,
    pub total_mb: f64,
}

/// Downloads a verified GitHub Release installer, verifies its SHA-256 against `SHA256SUMS.txt` when present,
/// and launches the Inno Setup updater cleanly.
pub async fn download_and_launch_update(
    window: &WebviewWindow,
    setup_url: &str,
    sums_url: Option<&str>,
    version_tag: &str,
    silent: bool,
) -> Result<String, String> {
    if !setup_url.starts_with("https://github.com/LinYiZhiYao/")
        && !setup_url.starts_with("https://github.com/linyizhiyao/")
        && !setup_url.starts_with("https://objects.githubusercontent.com/")
    {
        return Err("拒绝下载非官方仓库来源的安装包链接".into());
    }

    let emit_prog = |stage: &str, percent: u8, dl: u64, total: u64| {
        let _ = window.emit(
            "update-progress",
            UpdateProgressEvent {
                stage: stage.to_string(),
                percent,
                downloaded_mb: (dl as f64) / (1024.0 * 1024.0),
                total_mb: (total as f64) / (1024.0 * 1024.0),
            },
        );
    };

    emit_prog("正在连接 GitHub Releases 下载安装包...", 3, 0, 0);
    let dl_client = build_download_client();
    let mut resp = dl_client
        .get(setup_url)
        .send()
        .await
        .map_err(|e| format!("下载更新失败: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!("下载返回 HTTP {}", resp.status().as_u16()));
    }

    let total_bytes = resp.content_length().unwrap_or(0);
    let fname = setup_url
        .rsplit('/')
        .next()
        .filter(|s| s.to_ascii_lowercase().ends_with(".exe"))
        .unwrap_or("Tsuru-Launcher-Rust-Setup.exe")
        .to_string();
    let safe_tag: String = version_tag
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-' || *c == '_')
        .collect();
    let updates_dir = tsuru_local_cache_dir().join("updates");
    fs::create_dir_all(&updates_dir).map_err(|e| e.to_string())?;
    let out_path = updates_dir.join(if safe_tag.is_empty() {
        fname.clone()
    } else {
        format!("Tsuru-Launcher-Rust-Setup-{}.exe", safe_tag)
    });

    let mut file = fs::File::create(&out_path).map_err(|e| format!("创建临时安装包失败: {}", e))?;
    let mut hasher = Sha256::new();
    let mut downloaded: u64 = 0;
    let mut last_pct: u8 = 0;

    while let Some(chunk) = resp.chunk().await.map_err(|e| format!("读取下载流失败: {}", e))? {
        file.write_all(&chunk).map_err(|e| e.to_string())?;
        hasher.update(&chunk);
        downloaded += chunk.len() as u64;
        let pct = if total_bytes > 0 {
            ((downloaded as f64 / total_bytes as f64) * 88.0).min(88.0) as u8
        } else {
            ((downloaded / (100 * 1024)).min(80) + 5) as u8
        };
        if pct >= last_pct + 2 || pct == 88 {
            last_pct = pct;
            emit_prog("正在下载更新安装包...", pct, downloaded, total_bytes);
        }
    }
    drop(file);

    let actual_sha256 = hex::encode(hasher.finalize());
    let mut verified_msg = format!("SHA-256: {}…", &actual_sha256[..12]);

    if let Some(s_url) = sums_url.filter(|s| !s.trim().is_empty()) {
        emit_prog("正在校对 SHA256SUMS.txt 数字签名...", 92, downloaded, total_bytes);
        let client = build_http_client();
        if let Ok(sr) = client.get(s_url).send().await {
            if sr.status().is_success() {
                if let Ok(txt) = sr.text().await {
                    let expected = txt.lines().find_map(|line| {
                        let mut parts = line.split_whitespace();
                        let hash = parts.next()?;
                        let name = parts.next()?;
                        if name.eq_ignore_ascii_case(&fname)
                            || name.to_ascii_lowercase().ends_with(".exe")
                        {
                            Some(hash.to_ascii_lowercase())
                        } else {
                            None
                        }
                    });
                    if let Some(exp) = expected {
                        if exp != actual_sha256 {
                            let _ = fs::remove_file(&out_path);
                            return Err(format!(
                                "安装包 SHA-256 校验失败，已自动拦截删除！期望 {}… 实际 {}…",
                                &exp[..12.min(exp.len())],
                                &actual_sha256[..12]
                            ));
                        }
                        verified_msg = format!("SHA-256 校验通过 ({}…)", &actual_sha256[..12]);
                    }
                }
            }
        }
    }

    emit_prog("校验完成，正在拉起安装程序...", 100, downloaded, total_bytes);
    let mut cmd = std::process::Command::new(&out_path);
    if silent {
        cmd.args(["/SILENT", "/CLOSEAPPLICATIONS", "/RESTARTAPPLICATIONS"]);
    }
    cmd.spawn()
        .map_err(|e| format!("拉起安装向导失败: {}", e))?;

    Ok(format!("已启动新版安装器（{}）", verified_msg))
}
