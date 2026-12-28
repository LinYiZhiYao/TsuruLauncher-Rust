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

pub fn is_safe_single_segment(s: &str) -> bool {
    let t = s.trim();
    if t.is_empty() || t == "." || t == ".." || t.contains('/') || t.contains('\\') || t.contains(':') || t.contains('\0') {
        return false;
    }
    let mut comps = Path::new(t).components();
    matches!(comps.next(), Some(Component::Normal(_))) && comps.next().is_none()
}

fn instance_backups_dir(instance_id: &str) -> PathBuf {
    let safe: String = instance_id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' { c } else { '_' })
        .collect();
    let folder = if is_safe_single_segment(&safe) {
        safe
    } else {
        "default".to_string()
    };
    let dir = tsuru_appdata_dir().join("backups").join(folder);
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
    if !is_safe_single_segment(folder_name) {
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
    if !is_safe_single_segment(clean_name) {
        return Err("无效的目标世界名称".into());
    }
    // Step 1: Validate & extract archive into a staging temp folder FIRST (so corrupted ZIP never destroys the live world!)
    let f = fs::File::open(backup_path).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(f).map_err(|e| format!("无法打开备份压缩包: {}", e))?;

    let saves_dir = game_dir.join("saves");
    fs::create_dir_all(&saves_dir).map_err(|e| e.to_string())?;
    let stamp = chrono::Local::now().timestamp_millis();
    let tmp_dir = saves_dir.join(format!(".tsuru_restore_{}_{}", clean_name, stamp));
    fs::create_dir_all(&tmp_dir).map_err(|e| e.to_string())?;

    const MAX_TOTAL_BYTES: u64 = 2 * 1024 * 1024 * 1024;
    const MAX_FILE_BYTES: u64 = 512 * 1024 * 1024;
    let mut total_written = 0u64;
    let mut count = 0usize;
    let extract_res: Result<(), String> = (|| {
        for i in 0..archive.len() {
            let entry = archive.by_index(i).map_err(|e| e.to_string())?;
            let Some(rel) = safe_rel_path(entry.name()) else {
                continue;
            };
            let out_path = tmp_dir.join(rel);
            if entry.is_dir() {
                let _ = fs::create_dir_all(&out_path);
            } else {
                if let Some(parent) = out_path.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                let mut out = fs::File::create(&out_path).map_err(|e| e.to_string())?;
                let mut limited = std::io::Read::take(entry, MAX_FILE_BYTES + 1);
                let n = std::io::copy(&mut limited, &mut out).map_err(|e| e.to_string())?;
                if n > MAX_FILE_BYTES {
                    return Err("备份包内单文件超过 512 MB 安全上限，已中止还原".into());
                }
                total_written = total_written.saturating_add(n);
                if total_written > MAX_TOTAL_BYTES {
                    return Err("备份包解压总体积超过 2 GB 安全上限，已中止还原".into());
                }
                count += 1;
            }
        }
        Ok(())
    })();
    if let Err(e) = extract_res {
        let _ = fs::remove_dir_all(&tmp_dir);
        return Err(e);
    }

    // Step 2: Extraction succeeded — now safely recycle old world & swap staging dir into place!
    let target_dir = saves_dir.join(clean_name);
    if target_dir.exists() {
        if let Err(e) = win_dialog::delete_to_recycle_bin(&target_dir) {
            let _ = fs::remove_dir_all(&tmp_dir);
            return Err(e);
        }
    }
    if let Err(e) = fs::rename(&tmp_dir, &target_dir) {
        let _ = fs::remove_dir_all(&tmp_dir);
        return Err(format!("替换还原目录失败: {}", e));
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
        let ps = "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8;\
             Add-Type -AssemblyName System.Windows.Forms;\
             Add-Type -AssemblyName System.Drawing;\
             $img=[System.Drawing.Image]::FromFile($env:TSURU_IMG_PATH);\
             [System.Windows.Forms.Clipboard]::SetImage($img);\
             $img.Dispose();";
        let status = std::process::Command::new("powershell.exe")
            .env("TSURU_IMG_PATH", path)
            .args(["-NoProfile", "-STA", "-NonInteractive", "-Command", ps])
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .map_err(|e| format!("调用剪贴板失败: {}", e))?;
        if !status.success() {
            return Err("写入图片到 Windows 剪贴板失败".into());
        }
    }
    Ok(())
}

// ── Rich Resource Packs (`pack.png` + `pack.mcmeta`) ─────────────────────────

#[derive(Debug, Clone, Serialize)]
pub struct RichResourcePack {
    pub path: String,
    pub name: String,
    pub description: String,
    pub pack_format: u32,
    pub mc_version_hint: String,
    pub size_kb: u64,
    pub disabled: bool,
    pub is_dir: bool,
    pub icon_data_url: Option<String>,
}

fn pack_format_to_mc(fmt: u32) -> String {
    match fmt {
        0 => String::new(),
        1..=3 => "1.6–1.12".into(),
        4 => "1.13–1.14".into(),
        5..=6 => "1.15–1.16".into(),
        7..=8 => "1.17–1.18".into(),
        9..=13 => "1.19.x".into(),
        15..=22 => "1.20.x".into(),
        32..=34 => "1.21–1.21.1".into(),
        42..=46 => "1.21.2–1.21.4".into(),
        55..=64 => "1.21.5+".into(),
        n => format!("格式 {}", n),
    }
}

fn strip_mc_codes(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        if c == '§' {
            let _ = chars.next();
            continue;
        }
        if c == '\n' || c == '\r' {
            out.push(' ');
        } else {
            out.push(c);
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn parse_mcmeta_json(raw: &str) -> (String, u32) {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(raw) else {
        return (String::new(), 0);
    };
    let pack = v.get("pack");
    let fmt = pack
        .and_then(|p| p.get("pack_format"))
        .and_then(|n| n.as_u64())
        .unwrap_or(0) as u32;
    let desc_raw = pack
        .and_then(|p| p.get("description"))
        .map(|d| {
            if let Some(s) = d.as_str() {
                s.to_string()
            } else if let Some(s) = d.get("text").and_then(|x| x.as_str()) {
                s.to_string()
            } else {
                String::new()
            }
        })
        .unwrap_or_default();
    (strip_mc_codes(&desc_raw), fmt)
}

pub fn list_resource_packs_rich(game_dir: &Path) -> Vec<RichResourcePack> {
    let dir = game_dir.join("resourcepacks");
    let Ok(rd) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in rd.flatten() {
        let p = entry.path();
        let fname = p.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();
        if fname.starts_with('.') {
            continue;
        }
        let is_dir = p.is_dir();
        let low = fname.to_ascii_lowercase();
        let disabled = low.ends_with(".disabled");
        if !is_dir && !low.ends_with(".zip") && !low.ends_with(".zip.disabled") {
            continue;
        }
        let size_kb = fs::metadata(&p).map(|m| (m.len() / 1024).max(1)).unwrap_or(1);
        let mut description = String::new();
        let mut pack_format = 0u32;
        let mut icon_data_url: Option<String> = None;

        if is_dir {
            if let Ok(raw) = fs::read_to_string(p.join("pack.mcmeta")) {
                let (d, f) = parse_mcmeta_json(&raw);
                description = d;
                pack_format = f;
            }
            if let Ok(bytes) = fs::read(p.join("pack.png")) {
                icon_data_url = Some(format!(
                    "data:image/png;base64,{}",
                    base64::engine::general_purpose::STANDARD.encode(bytes)
                ));
            }
        } else if let Ok(file) = fs::File::open(&p) {
            if let Ok(mut zip) = zip::ZipArchive::new(file) {
                if let Ok(meta_e) = zip.by_name("pack.mcmeta") {
                    let mut buf = String::new();
                    if std::io::Read::read_to_string(&mut std::io::Read::take(meta_e, 128 * 1024), &mut buf).is_ok() {
                        let (d, f) = parse_mcmeta_json(&buf);
                        description = d;
                        pack_format = f;
                    }
                }
                if let Ok(img_e) = zip.by_name("pack.png") {
                    let mut buf = Vec::new();
                    if std::io::Read::read_to_end(&mut std::io::Read::take(img_e, 2_000_001), &mut buf).is_ok()
                        && buf.len() <= 2_000_000
                    {
                        icon_data_url = Some(format!(
                            "data:image/png;base64,{}",
                            base64::engine::general_purpose::STANDARD.encode(buf)
                        ));
                    }
                }
            }
        }

        let clean_name = strip_mc_codes(
            fname
                .trim_end_matches(".disabled")
                .trim_end_matches(".zip"),
        )
        .trim()
        .to_string();
        out.push(RichResourcePack {
            path: p.to_string_lossy().to_string(),
            name: clean_name,
            description,
            pack_format,
            mc_version_hint: pack_format_to_mc(pack_format),
            size_kb,
            disabled,
            is_dir,
            icon_data_url,
        });
    }
    out.sort_by(|a, b| a.disabled.cmp(&b.disabled).then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase())));
    out
}

// ── Mod Config File Editor (`config/*.json|*.toml|*.properties|*.cfg`) ───────

#[derive(Debug, Clone, Serialize)]
pub struct ConfigFileEntry {
    pub path: String,
    pub rel_path: String,
    pub name: String,
    pub ext: String,
    pub size_kb: u64,
    pub modified_label: String,
}

pub fn list_config_files(game_dir: &Path) -> Vec<ConfigFileEntry> {
    let cfg_dir = game_dir.join("config");
    if !cfg_dir.is_dir() {
        return Vec::new();
    }
    let mut rows = Vec::new();
    for entry in WalkDir::new(&cfg_dir).max_depth(3).into_iter().flatten() {
        if !entry.file_type().is_file() {
            continue;
        }
        let p = entry.path();
        let ext = p
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if !matches!(ext.as_str(), "json" | "json5" | "toml" | "properties" | "cfg" | "txt" | "yml" | "yaml") {
            continue;
        }
        let rel = p
            .strip_prefix(&cfg_dir)
            .map(|r| r.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();
        let meta = fs::metadata(p).ok();
        let size_kb = meta.as_ref().map(|m| (m.len() / 1024).max(1)).unwrap_or(1);
        let ts = meta
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let modified_label = chrono::DateTime::from_timestamp(ts, 0)
            .map(|dt| dt.with_timezone(&chrono::Local).format("%Y-%m-%d %H:%M").to_string())
            .unwrap_or_else(|| "-".into());
        rows.push(ConfigFileEntry {
            path: p.to_string_lossy().to_string(),
            rel_path: rel,
            name,
            ext,
            size_kb,
            modified_label,
        });
    }
    rows.sort_by(|a, b| a.rel_path.to_ascii_lowercase().cmp(&b.rel_path.to_ascii_lowercase()));
    rows.into_iter().take(200).collect()
}

pub fn read_config_file(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| format!("读取配置失败: {}", e))?;
    if bytes.len() > 512 * 1024 {
        return Err("配置文件大于 512 KB，建议用外部编辑器打开".into());
    }
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

pub fn save_config_file(path: &Path, content: &str) -> Result<String, String> {
    if !path.is_file() {
        return Err("目标配置文件不存在".into());
    }
    // Automatic .bak safety copy before overwrite
    let bak = path.with_extension(format!(
        "{}.bak",
        path.extension().and_then(|s| s.to_str()).unwrap_or("cfg")
    ));
    let _ = fs::copy(path, &bak);
    fs::write(path, content).map_err(|e| format!("保存配置失败: {}", e))?;
    Ok(bak.to_string_lossy().to_string())
}

// ── Instance Mod Diff & One-Click Sync ───────────────────────────────────────

#[derive(Debug, Clone, Serialize)]
pub struct DiffModItem {
    pub mod_id: String,
    pub display_name: String,
    pub file_name: String,
    pub version: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiffVersionPair {
    pub mod_id: String,
    pub display_name: String,
    pub left_version: String,
    pub right_version: String,
    pub left_path: String,
    pub right_path: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct InstanceDiffReport {
    pub left_id: String,
    pub right_id: String,
    pub left_total: usize,
    pub right_total: usize,
    pub common_count: usize,
    pub only_left: Vec<DiffModItem>,
    pub only_right: Vec<DiffModItem>,
    pub version_diffs: Vec<DiffVersionPair>,
}

pub fn diff_two_instances(
    left_id: &str,
    left_game_dir: &Path,
    right_id: &str,
    right_game_dir: &Path,
) -> InstanceDiffReport {
    use crate::core::mods;
    use std::collections::HashMap;
    let mut lmods: Vec<mods::ModJarInfo> = mods::scan_mods_dir(&left_game_dir.join("mods"))
        .into_iter()
        .filter(|m| !m.disabled)
        .collect();
    let mut rmods: Vec<mods::ModJarInfo> = mods::scan_mods_dir(&right_game_dir.join("mods"))
        .into_iter()
        .filter(|m| !m.disabled)
        .collect();
    lmods.sort_by(|a, b| a.file_name.to_ascii_lowercase().cmp(&b.file_name.to_ascii_lowercase()));
    rmods.sort_by(|a, b| a.file_name.to_ascii_lowercase().cmp(&b.file_name.to_ascii_lowercase()));

    let key_of = |m: &mods::ModJarInfo| -> String {
        if !m.mod_id.trim().is_empty() {
            m.mod_id.trim().to_ascii_lowercase()
        } else {
            m.file_name.to_ascii_lowercase()
        }
    };

    let lmap: HashMap<String, &mods::ModJarInfo> = lmods.iter().map(|m| (key_of(m), m)).collect();
    let rmap: HashMap<String, &mods::ModJarInfo> = rmods.iter().map(|m| (key_of(m), m)).collect();

    let mut only_left = Vec::new();
    let mut only_right = Vec::new();
    let mut version_diffs = Vec::new();
    let mut common_count = 0usize;

    for (k, lm) in &lmap {
        match rmap.get(k) {
            None => only_left.push(DiffModItem {
                mod_id: k.clone(),
                display_name: lm.display_name.clone(),
                file_name: lm.file_name.clone(),
                version: lm.version.clone(),
                path: lm.path.to_string_lossy().to_string(),
            }),
            Some(rm) => {
                common_count += 1;
                if lm.version != rm.version && (!lm.version.is_empty() || !rm.version.is_empty()) {
                    version_diffs.push(DiffVersionPair {
                        mod_id: k.clone(),
                        display_name: lm.display_name.clone(),
                        left_version: lm.version.clone(),
                        right_version: rm.version.clone(),
                        left_path: lm.path.to_string_lossy().to_string(),
                        right_path: rm.path.to_string_lossy().to_string(),
                    });
                }
            }
        }
    }
    for (k, rm) in &rmap {
        if !lmap.contains_key(k) {
            only_right.push(DiffModItem {
                mod_id: k.clone(),
                display_name: rm.display_name.clone(),
                file_name: rm.file_name.clone(),
                version: rm.version.clone(),
                path: rm.path.to_string_lossy().to_string(),
            });
        }
    }
    only_left.sort_by(|a, b| a.display_name.cmp(&b.display_name));
    only_right.sort_by(|a, b| a.display_name.cmp(&b.display_name));
    version_diffs.sort_by(|a, b| a.display_name.cmp(&b.display_name));

    InstanceDiffReport {
        left_id: left_id.to_string(),
        right_id: right_id.to_string(),
        left_total: lmods.len(),
        right_total: rmods.len(),
        common_count,
        only_left,
        only_right,
        version_diffs,
    }
}

pub fn copy_mod_to_instance(src_path: &Path, dst_game_dir: &Path) -> Result<String, String> {
    if !src_path.is_file() {
        return Err("源 Mod 文件不存在".into());
    }
    let fname = src_path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| "无效的文件名".to_string())?;
    let mods_dir = dst_game_dir.join("mods");
    fs::create_dir_all(&mods_dir).map_err(|e| e.to_string())?;
    let dest = mods_dir.join(fname);
    fs::copy(src_path, &dest).map_err(|e| format!("同步复制失败: {}", e))?;
    Ok(fname.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn config_editor_creates_backup_and_saves() {
        let ts = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let dir = PathBuf::from(std::env::temp_dir()).join(format!("tsuru_cfg_{}", ts));
        fs::create_dir_all(dir.join("config")).unwrap();
        let fpath = dir.join("config").join("test.json");
        fs::write(&fpath, "{\"a\":1}").unwrap();

        let files = list_config_files(&dir);
        assert_eq!(files.len(), 1);
        assert_eq!(read_config_file(&fpath).unwrap(), "{\"a\":1}");

        save_config_file(&fpath, "{\"a\":2}").unwrap();
        assert_eq!(read_config_file(&fpath).unwrap(), "{\"a\":2}");
        assert_eq!(fs::read_to_string(dir.join("config").join("test.json.bak")).unwrap(), "{\"a\":1}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn instance_diff_and_copy_mod() {
        let ts = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = PathBuf::from(std::env::temp_dir()).join(format!("tsuru_diff_{}", ts));
        let d1 = root.join("instA");
        let d2 = root.join("instB");
        fs::create_dir_all(d1.join("mods")).unwrap();
        fs::create_dir_all(d2.join("mods")).unwrap();
        fs::write(d1.join("mods").join("common.jar"), b"x").unwrap();
        fs::write(d2.join("mods").join("common.jar"), b"x").unwrap();
        fs::write(d1.join("mods").join("only_a.jar"), b"a").unwrap();
        fs::write(d2.join("mods").join("only_b.jar"), b"b").unwrap();

        let rep = diff_two_instances("A", &d1, "B", &d2);
        assert_eq!(rep.common_count, 1);
        assert_eq!(rep.only_left.len(), 1);
        assert_eq!(rep.only_right.len(), 1);

        copy_mod_to_instance(&d1.join("mods").join("only_a.jar"), &d2).unwrap();
        assert!(d2.join("mods").join("only_a.jar").is_file());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn single_segment_guard_blocks_traversal() {
        assert!(is_safe_single_segment("1.21.4-Fabric"));
        assert!(is_safe_single_segment("我的世界存档 01"));
        assert!(!is_safe_single_segment(""));
        assert!(!is_safe_single_segment("."));
        assert!(!is_safe_single_segment(".."));
        assert!(!is_safe_single_segment("../escape"));
        assert!(!is_safe_single_segment("a\\b"));
        assert!(!is_safe_single_segment("C:evil"));
        assert!(!is_safe_single_segment("foo\0bar"));
    }
}
