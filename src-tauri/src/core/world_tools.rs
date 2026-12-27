use crate::core::config::tsuru_appdata_dir;
use crate::core::nbt;
use crate::core::win_dialog;
use base64::Engine;
use serde::Serialize;
use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize)]
pub struct RichWorldInfo {
    pub folder_name: String,
    pub level_name: String,
    pub path: String,
    pub game_mode: String,
    pub hardcore: bool,
    pub difficulty: String,
    pub seed: String,
    pub version_name: String,
    pub allow_commands: bool,
    pub day_count: i64,
    pub size_mb: f64,
    pub last_played_label: String,
    pub icon_data_url: Option<String>,
    pub backup_count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct WorldBackupInfo {
    pub path: String,
    pub file_name: String,
    pub world_name: String,
    pub size_kb: u64,
    pub created_label: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScreenshotItem {
    pub path: String,
    pub file_name: String,
    pub width: u32,
    pub height: u32,
    pub size_kb: u64,
    pub taken_label: String,
    pub thumb_data_url: String,
}

fn instance_backups_dir(instance_id: &str) -> PathBuf {
    let safe: String = instance_id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' { c } else { '_' })
        .collect();
    let dir = tsuru_appdata_dir()
        .join("backups")
        .join(if safe.is_empty() { "default".to_string() } else { safe });
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn list_world_backups(instance_id: &str) -> Vec<WorldBackupInfo> {
    let dir = instance_backups_dir(instance_id);
    let Ok(rd) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut rows: Vec<(i64, WorldBackupInfo)> = Vec::new();
    for entry in rd.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let fname = p.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();
        if !fname.to_ascii_lowercase().ends_with(".zip") {
            continue;
        }
        let meta = fs::metadata(&p).ok();
        let size_kb = meta.as_ref().map(|m| (m.len() / 1024).max(1)).unwrap_or(1);
        let ts = meta
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let created_label = chrono::DateTime::from_timestamp(ts, 0)
            .map(|dt| dt.with_timezone(&chrono::Local).format("%Y-%m-%d %H:%M").to_string())
            .unwrap_or_else(|| "-".into());
        let stem = fname.trim_end_matches(".zip");
        // Pattern: `<world>_YYYYMMDD_HHMMSS`
        let world_name = if stem.len() > 16 {
            let split_at = stem.len() - 16;
            if stem.as_bytes().get(split_at) == Some(&b'_') {
                stem[..split_at].to_string()
            } else {
                stem.to_string()
            }
        } else {
            stem.to_string()
        };
        rows.push((
            ts,
            WorldBackupInfo {
                path: p.to_string_lossy().to_string(),
                file_name: fname,
                world_name,
                size_kb,
                created_label,
            },
        ));
    }
    rows.sort_by(|a, b| b.0.cmp(&a.0));
    rows.into_iter().map(|(_, b)| b).collect()
}

pub fn list_worlds_rich(game_dir: &Path, instance_id: &str) -> Vec<RichWorldInfo> {
    let saves = game_dir.join("saves");
    let Ok(rd) = fs::read_dir(&saves) else {
        return Vec::new();
    };
    let backups = list_world_backups(instance_id);
    let mut rows: Vec<(i64, RichWorldInfo)> = Vec::new();

    for entry in rd.flatten() {
        let p = entry.path();
        if !p.is_dir() {
            continue;
        }
        let folder_name = p.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();
        if folder_name.starts_with('.') {
            continue;
        }

        let mut level_name = folder_name.clone();
        let mut game_mode = "生存".to_string();
        let mut hardcore = false;
        let mut difficulty = "普通".to_string();
        let mut seed = String::new();
        let mut version_name = String::new();
        let mut allow_commands = false;
        let mut day_count = 0i64;
        let mut nbt_last_played = 0i64;

        let level_dat = p.join("level.dat");
        if level_dat.is_file() {
            if let Ok((_, _, root)) = nbt::parse_nbt_file(&level_dat) {
                if let Some(data) = root.get("Data") {
                    if let Some(n) = data.get("LevelName").and_then(|t| t.as_str()) {
                        if !n.trim().is_empty() {
                            level_name = n.trim().to_string();
                        }
                    }
                    hardcore = data.get("hardcore").and_then(|t| t.as_i64()).unwrap_or(0) != 0;
                    if let Some(gt) = data.get("GameType").and_then(|t| t.as_i64()) {
                        game_mode = match gt {
                            0 => if hardcore { "极限".into() } else { "生存".into() },
                            1 => "创造".into(),
                            2 => "冒险".into(),
                            3 => "旁观".into(),
                            _ => "生存".into(),
                        };
                    }
                    if let Some(diff) = data.get("Difficulty").and_then(|t| t.as_i64()) {
                        difficulty = match diff {
                            0 => "和平".into(),
                            1 => "简单".into(),
                            2 => "普通".into(),
                            3 => "困难".into(),
                            _ => "普通".into(),
                        };
                    }
                    if let Some(s) = data
                        .get("WorldGenSettings")
                        .and_then(|w| w.get("seed"))
                        .and_then(|t| t.as_i64())
                        .or_else(|| data.get("RandomSeed").and_then(|t| t.as_i64()))
                    {
                        seed = s.to_string();
                    }
                    if let Some(vn) = data
                        .get("Version")
                        .and_then(|v| v.get("Name"))
                        .and_then(|t| t.as_str())
                    {
                        version_name = vn.to_string();
                    }
                    allow_commands = data.get("allowCommands").and_then(|t| t.as_i64()).unwrap_or(0) != 0;
                    if let Some(dt) = data.get("DayTime").and_then(|t| t.as_i64()) {
                        day_count = (dt / 24_000).max(0);
                    }
                    if let Some(lp) = data.get("LastPlayed").and_then(|t| t.as_i64()) {
                        nbt_last_played = lp / 1000;
                    }
                }
            }
        }

        let fs_ts = fs::metadata(&level_dat)
            .or_else(|_| fs::metadata(&p))
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let ts = if nbt_last_played > 0 { nbt_last_played } else { fs_ts };
        let last_played_label = chrono::DateTime::from_timestamp(ts, 0)
            .map(|dt| dt.with_timezone(&chrono::Local).format("%Y-%m-%d %H:%M").to_string())
            .unwrap_or_else(|| "-".into());

        let mut total_bytes: u64 = 0;
        for w in WalkDir::new(&p).max_depth(4).into_iter().flatten() {
            if w.file_type().is_file() {
                total_bytes += w.metadata().map(|m| m.len()).unwrap_or(0);
            }
        }
        let size_mb = (total_bytes as f64) / (1024.0 * 1024.0);

        let icon_path = p.join("icon.png");
        let icon_data_url = if icon_path.is_file() {
            fs::read(&icon_path).ok().map(|bytes| {
                format!(
                    "data:image/png;base64,{}",
                    base64::engine::general_purpose::STANDARD.encode(bytes)
                )
            })
        } else {
            None
        };

        let backup_count = backups
            .iter()
            .filter(|b| b.world_name.eq_ignore_ascii_case(&folder_name))
            .count();

        rows.push((
            ts,
            RichWorldInfo {
                folder_name,
                level_name,
                path: p.to_string_lossy().to_string(),
                game_mode,
                hardcore,
                difficulty,
                seed,
                version_name,
                allow_commands,
                day_count,
                size_mb,
                last_played_label,
                icon_data_url,
                backup_count,
            },
        ));
    }

    rows.sort_by(|a, b| b.0.cmp(&a.0));
    rows.into_iter().map(|(_, w)| w).collect()
}

pub fn backup_world_zip(
    game_dir: &Path,
    instance_id: &str,
    folder_name: &str,
) -> Result<WorldBackupInfo, String> {
    if folder_name.contains('/') || folder_name.contains('\\') || folder_name.contains("..") {
        return Err("无效的世界目录名".into());
    }
    let world_dir = game_dir.join("saves").join(folder_name);
    if !world_dir.is_dir() {
        return Err(format!("未找到存档目录: {}", world_dir.display()));
    }
    let stamp = chrono::Local::now().format("%Y%m%d_%H%M%S").to_string();
    let file_name = format!("{}_{}.zip", folder_name, stamp);
    let out_path = instance_backups_dir(instance_id).join(&file_name);

    let file = fs::File::create(&out_path).map_err(|e| format!("创建备份文件失败: {}", e))?;
    let mut zip = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    for entry in WalkDir::new(&world_dir).into_iter().flatten() {
        let p = entry.path();
        if !entry.file_type().is_file() {
            continue;
        }
        // Skip session.lock so running/locked worlds still back up smoothly
        if p.file_name().and_then(|s| s.to_str()) == Some("session.lock") {
            continue;
        }
        let Ok(rel) = p.strip_prefix(&world_dir) else {
            continue;
        };
        let rel_str = rel.to_string_lossy().replace('\\', "/");
        if rel_str.is_empty() {
            continue;
        }
        if let Ok(bytes) = fs::read(p) {
            zip.start_file(&rel_str, opts).map_err(|e| e.to_string())?;
            zip.write_all(&bytes).map_err(|e| e.to_string())?;
        }
    }
    zip.finish().map_err(|e| e.to_string())?;

    let size_kb = fs::metadata(&out_path)
        .map(|m| (m.len() / 1024).max(1))
        .unwrap_or(1);
    Ok(WorldBackupInfo {
        path: out_path.to_string_lossy().to_string(),
        file_name,
        world_name: folder_name.to_string(),
        size_kb,
        created_label: chrono::Local::now().format("%Y-%m-%d %H:%M").to_string(),
    })
}

fn safe_rel_path(raw: &str) -> Option<PathBuf> {
    let norm = raw.replace('\\', "/");
    let mut out = PathBuf::new();
    for comp in Path::new(&norm).components() {
        match comp {
            Component::Normal(seg) => out.push(seg),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    if out.as_os_str().is_empty() { None } else { Some(out) }
}

pub fn restore_world_backup(
    game_dir: &Path,
    backup_path: &Path,
    world_name: &str,
) -> Result<String, String> {
    if !backup_path.is_file() {
        return Err("备份 ZIP 文件不存在".into());
    }
    let clean_name = world_name.trim();
    if clean_name.is_empty() || clean_name.contains('/') || clean_name.contains('\\') || clean_name.contains("..") {
        return Err("无效的目标世界名称".into());
    }
    let target_dir = game_dir.join("saves").join(clean_name);
    // Safely move current world folder to Windows Recycle Bin before overwriting!
    if target_dir.exists() {
        win_dialog::delete_to_recycle_bin(&target_dir)?;
    }
    fs::create_dir_all(&target_dir).map_err(|e| e.to_string())?;

    let f = fs::File::open(backup_path).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(f).map_err(|e| format!("无法打开备份压缩包: {}", e))?;
    let mut count = 0usize;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let Some(rel) = safe_rel_path(entry.name()) else {
            continue;
        };
        let out_path = target_dir.join(rel);
        if entry.is_dir() {
            let _ = fs::create_dir_all(&out_path);
        } else {
            if let Some(parent) = out_path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let mut out = fs::File::create(&out_path).map_err(|e| e.to_string())?;
            std::io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
            count += 1;
        }
    }
    Ok(format!("已还原世界「{}」（{} 个文件，旧存档已安全移入回收站）", clean_name, count))
}

pub fn list_screenshots_gallery(game_dir: &Path) -> Vec<ScreenshotItem> {
    let dir = game_dir.join("screenshots");
    let Ok(rd) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut candidates: Vec<(i64, PathBuf, String, u64)> = Vec::new();
    for entry in rd.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let fname = p.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();
        let low = fname.to_ascii_lowercase();
        if !(low.ends_with(".png") || low.ends_with(".jpg") || low.ends_with(".jpeg") || low.ends_with(".webp")) {
            continue;
        }
        let meta = fs::metadata(&p).ok();
        let size_kb = meta.as_ref().map(|m| (m.len() / 1024).max(1)).unwrap_or(1);
        let ts = meta
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        candidates.push((ts, p, fname, size_kb));
    }
    candidates.sort_by(|a, b| b.0.cmp(&a.0));

    let mut items = Vec::new();
    for (ts, p, fname, size_kb) in candidates.into_iter().take(48) {
        let Ok(img) = image::open(&p) else { continue };
        let width = img.width();
        let height = img.height();
        let thumb = img.thumbnail(420, 240);
        let mut buf = std::io::Cursor::new(Vec::new());
        if thumb.write_to(&mut buf, image::ImageFormat::Jpeg).is_err() {
            continue;
        }
        let b64 = base64::engine::general_purpose::STANDARD.encode(buf.into_inner());
        let taken_label = chrono::DateTime::from_timestamp(ts, 0)
            .map(|dt| dt.with_timezone(&chrono::Local).format("%Y-%m-%d %H:%M").to_string())
            .unwrap_or_else(|| "-".into());
        items.push(ScreenshotItem {
            path: p.to_string_lossy().to_string(),
            file_name: fname,
            width,
            height,
            size_kb,
            taken_label,
            thumb_data_url: format!("data:image/jpeg;base64,{}", b64),
        });
    }
    items
}

pub fn copy_image_to_clipboard(path: &Path) -> Result<(), String> {
    if !path.is_file() {
        return Err("截图文件不存在".into());
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        let p_str = path.to_string_lossy().replace('\'', "''");
        let ps = format!(
            "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8;\
             Add-Type -AssemblyName System.Windows.Forms;\
             Add-Type -AssemblyName System.Drawing;\
             $img=[System.Drawing.Image]::FromFile('{p}');\
             [System.Windows.Forms.Clipboard]::SetImage($img);\
             $img.Dispose();",
            p = p_str
        );
        let status = std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-STA", "-NonInteractive", "-Command", &ps])
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .map_err(|e| format!("调用剪贴板失败: {}", e))?;
        if !status.success() {
            return Err("写入图片到 Windows 剪贴板失败".into());
        }
    }
    Ok(())
}
