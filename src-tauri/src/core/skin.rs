use crate::core::auth::{Account, AccountKind};
use crate::core::config::tsuru_appdata_dir;
use crate::core::modrinth::build_http_client;
use crate::core::win_dialog;
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use image::{ImageBuffer, Rgba, RgbaImage};
use serde_json::Value;
use sha1::{Digest, Sha1};
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct SavedSkin {
    pub name: String,
    pub path: Option<PathBuf>,
    pub raw_png_bytes: Option<Vec<u8>>,
    pub preview_rgba: (u32, u32, Vec<u8>),
    pub texture: Arc<RgbaImage>,
    pub is_official: bool,
    pub is_account: bool,
    pub is_current_account: bool,
    pub default_slim: bool,
}

impl SavedSkin {
    pub fn png_bytes(&self) -> Result<Vec<u8>, String> {
        if let Some(ref b) = self.raw_png_bytes {
            return Ok(b.clone());
        }
        if let Some(ref p) = self.path {
            if let Ok(b) = std::fs::read(p) {
                return Ok(b);
            }
        }
        let mut buf = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8((*self.texture).clone())
            .write_to(&mut buf, image::ImageFormat::Png)
            .map_err(|e| e.to_string())?;
        Ok(buf.into_inner())
    }
}

const OFFICIAL_SKINS: &[(&str, bool, &[u8])] = &[
    ("Steve", false, include_bytes!("../../assets/skins/Steve.png")),
    ("Alex", true, include_bytes!("../../assets/skins/Alex.png")),
    ("Ari", false, include_bytes!("../../assets/skins/Ari.png")),
    ("Efe", true, include_bytes!("../../assets/skins/Efe.png")),
    ("Kai", false, include_bytes!("../../assets/skins/Kai.png")),
    ("Makena", true, include_bytes!("../../assets/skins/Makena.png")),
    ("Noor", true, include_bytes!("../../assets/skins/Noor.png")),
    ("Sunny", false, include_bytes!("../../assets/skins/Sunny.png")),
    ("Zuri", false, include_bytes!("../../assets/skins/Zuri.png")),
];

fn pixel_hash(img: &RgbaImage) -> String {
    hex::encode(Sha1::digest(img.as_raw()))
}

pub fn match_official_skin_name(img: &RgbaImage) -> Option<&'static str> {
    let target = pixel_hash(img);
    for &(name, _, bytes) in OFFICIAL_SKINS {
        if let Ok(o) = image::load_from_memory(bytes) {
            if pixel_hash(&o.to_rgba8()) == target {
                return Some(name);
            }
        }
    }
    None
}

fn safe_filename_part(s: &str) -> String {
    let cleaned: String = s
        .chars()
        .map(|c| if "\\/:*?\"<>|".contains(c) { '_' } else { c })
        .collect();
    if cleaned.trim().is_empty() { "_unknown".into() } else { cleaned }
}

pub fn skins_root_dir() -> PathBuf {
    tsuru_appdata_dir().join("skins")
}

pub fn account_backup_dir(username: &str) -> PathBuf {
    skins_root_dir().join(".account").join(safe_filename_part(username))
}

/// Loads ALL skins 1:1 with `SkinService.cs`:
/// 1. Account backup skins under `%APPDATA%\TsuruLauncher\skins\.account\<username>\*.png` (honoring `.current` + pixel hash match).
/// 2. User-added custom skins at `%APPDATA%\TsuruLauncher\skins\*.png`.
/// 3. ALL 9 official Mojang skins embedded from `assets/skins/` with 3D-angled thumbnails!
pub fn load_saved_skins(username: &str) -> Vec<SavedSkin> {
    let mut list = Vec::new();
    let root = skins_root_dir();

    let acct_dir = account_backup_dir(username);
    let current_marker = std::fs::read_to_string(acct_dir.join(".current"))
        .ok()
        .map(|s| s.trim().to_string())
        .unwrap_or_default();

    let mut account_files: Vec<PathBuf> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&acct_dir) {
        for entry in rd.flatten() {
            let p = entry.path();
            if p.is_file() && is_png(&p) {
                account_files.push(p);
            }
        }
    }
    account_files.sort_by(|a, b| {
        let a_cur = a.file_name().and_then(|s| s.to_str()) == Some(current_marker.as_str());
        let b_cur = b.file_name().and_then(|s| s.to_str()) == Some(current_marker.as_str());
        b_cur.cmp(&a_cur).then_with(|| a.file_name().cmp(&b.file_name()))
    });

    for (idx, p) in account_files.into_iter().enumerate() {
        if let Ok(img) = image::open(&p) {
            let rgba = img.to_rgba8();
            let fname = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
            let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or(username);
            let is_cur = if !current_marker.is_empty() {
                fname.eq_ignore_ascii_case(&current_marker)
            } else {
                idx == 0
            };
            let display_name = if is_cur {
                if let Some(off) = match_official_skin_name(&rgba) {
                    format!("{}（账号）", off)
                } else {
                    format!("{}（账号）", username)
                }
            } else {
                format!("{}（历史）", stem)
            };
            let slim = detect_slim_from_texture(&rgba);
            let preview = render_3d_thumbnail(&rgba, slim);
            list.push(SavedSkin {
                name: display_name,
                path: Some(p),
                raw_png_bytes: None,
                preview_rgba: preview,
                texture: Arc::new(rgba),
                is_official: false,
                is_account: true,
                is_current_account: is_cur,
                default_slim: slim,
            });
        }
    }

    let mut custom_files: Vec<PathBuf> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&root) {
        for entry in rd.flatten() {
            let p = entry.path();
            if p.is_file() && is_png(&p) {
                custom_files.push(p);
            }
        }
    }
    custom_files.sort();
    for p in custom_files {
        if let Ok(img) = image::open(&p) {
            let rgba = img.to_rgba8();
            let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("Skin").to_string();
            let slim = detect_slim_from_texture(&rgba);
            let preview = render_3d_thumbnail(&rgba, slim);
            list.push(SavedSkin {
                name: stem,
                path: Some(p),
                raw_png_bytes: None,
                preview_rgba: preview,
                texture: Arc::new(rgba),
                is_official: false,
                is_account: false,
                is_current_account: false,
                default_slim: slim,
            });
        }
    }

    for &(name, slim, bytes) in OFFICIAL_SKINS {
        if let Ok(img) = image::load_from_memory(bytes) {
            let rgba = img.to_rgba8();
            let preview = render_3d_thumbnail(&rgba, slim);
            list.push(SavedSkin {
                name: name.to_string(),
                path: None,
                raw_png_bytes: Some(bytes.to_vec()),
                preview_rgba: preview,
                texture: Arc::new(rgba),
                is_official: true,
                is_account: false,
                is_current_account: false,
                default_slim: slim,
            });
        }
    }

    list
}

pub fn import_skin_file(src: &Path) -> Result<PathBuf, String> {
    let img = image::open(src).map_err(|e| format!("不是有效的 PNG 皮肤图片: {}", e))?;
    let (w, h) = (img.width(), img.height());
    if !(w == 64 && (h == 64 || h == 32)) && !(w == 128 && h == 128) {
        return Err(format!("皮肤尺寸应为 64×64、64×32 或 128×128（当前 {}×{}）", w, h));
    }
    let root = skins_root_dir();
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let stem = src.file_stem().and_then(|s| s.to_str()).unwrap_or("CustomSkin");
    let safe = safe_filename_part(stem);
    let mut dest = root.join(format!("{}.png", safe));
    let mut n = 2usize;
    while dest.exists() {
        dest = root.join(format!("{} ({}).png", safe, n));
        n += 1;
    }
    std::fs::copy(src, &dest).map_err(|e| e.to_string())?;
    Ok(dest)
}

pub fn delete_skin_to_recycle_bin(path: &Path) -> Result<(), String> {
    win_dialog::delete_to_recycle_bin(path)
}

/// Renders a crisp 64x64 pixel-art Minecraft head avatar (8x8 base face + alpha-blended 8x8 hat layer)
/// from any 64x64, 64x32, or 128x128 skin texture!
pub fn render_head_avatar_rgba(tex: &RgbaImage) -> (u32, u32, Vec<u8>) {
    let scale = (tex.width() / 64).max(1);
    let has_hat = tex.width() >= 48 * scale && tex.height() >= 16 * scale;
    let out_size = 64u32;
    let mut out = RgbaImage::new(out_size, out_size);
    for oy in 0..out_size {
        for ox in 0..out_size {
            let sx = (ox * 8 * scale) / out_size;
            let sy = (oy * 8 * scale) / out_size;
            let mut px = *tex.get_pixel((8 * scale + sx).min(tex.width() - 1), (8 * scale + sy).min(tex.height() - 1));
            if has_hat {
                let hat = *tex.get_pixel((40 * scale + sx).min(tex.width() - 1), (8 * scale + sy).min(tex.height() - 1));
                if hat[3] > 0 {
                    let a = hat[3] as f32 / 255.0;
                    for c in 0..3 {
                        px[c] = ((hat[c] as f32) * a + (px[c] as f32) * (1.0 - a)).round() as u8;
                    }
                    px[3] = 255;
                }
            }
            out.put_pixel(ox, oy, px);
        }
    }
    (out_size, out_size, out.into_raw())
}

/// Fetches current online skin for Microsoft OR Yggdrasil account, reads `metadata.model == "slim"`, and backs up without overwriting.
pub async fn fetch_account_skin(account: &Account) -> Result<(PathBuf, bool), String> {
    let clean_uuid: String = account.uuid.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if clean_uuid.len() != 32 {
        return Err("当前账号为离线模式，仅支持本地皮肤库".into());
    }
    let profile_url = match account.kind {
        AccountKind::Microsoft => {
            format!("https://sessionserver.mojang.com/session/minecraft/profile/{}", clean_uuid)
        }
        AccountKind::Yggdrasil if !account.yggdrasil_server.is_empty() => format!(
            "{}/sessionserver/session/minecraft/profile/{}",
            account.yggdrasil_server.trim_end_matches('/'),
            clean_uuid
        ),
        _ => return Err("离线账号无需同步在线皮肤".into()),
    };

    let client = build_http_client();
    let resp = client.get(&profile_url).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("皮肤服务器返回 HTTP {}", resp.status().as_u16()));
    }
    let root: Value = resp.json().await.map_err(|e| e.to_string())?;
    let tex_b64 = root
        .get("properties")
        .and_then(|p| p.as_array())
        .and_then(|arr| arr.iter().find(|item| item.get("name").and_then(|n| n.as_str()) == Some("textures")))
        .and_then(|item| item.get("value"))
        .and_then(|v| v.as_str())
        .ok_or("未找到 textures 属性")?;
    let decoded = B64.decode(tex_b64).map_err(|e| e.to_string())?;
    let tex_json: Value = serde_json::from_slice(&decoded).map_err(|e| e.to_string())?;
    let skin_obj = tex_json
        .get("textures")
        .and_then(|t| t.get("SKIN"))
        .ok_or("该账号未设置自定义皮肤")?;
    let skin_url = skin_obj.get("url").and_then(|u| u.as_str()).ok_or("缺少皮肤 URL")?;
    let is_slim = skin_obj
        .get("metadata")
        .and_then(|m| m.get("model"))
        .and_then(|s| s.as_str())
        .map(|m| m.eq_ignore_ascii_case("slim"))
        .unwrap_or(false);

    let bytes = client
        .get(skin_url)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;

    let saved = save_account_skin_backup(&account.username, &bytes).await?;
    Ok((saved, is_slim))
}

/// Backs up bytes into `.account/<username>/` (deduplicated by exact bytes) and updates `.current` marker.
pub async fn save_account_skin_backup(username: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    let backup_dir = account_backup_dir(username);
    tokio::fs::create_dir_all(&backup_dir).await.map_err(|e| e.to_string())?;

    if let Ok(rd) = std::fs::read_dir(&backup_dir) {
        for entry in rd.flatten() {
            let p = entry.path();
            if is_png(&p) {
                if let Ok(old) = std::fs::read(&p) {
                    if old == bytes {
                        if let Some(fname) = p.file_name().and_then(|s| s.to_str()) {
                            let _ = tokio::fs::write(backup_dir.join(".current"), fname).await;
                        }
                        return Ok(p);
                    }
                }
            }
        }
    }

    let preferred = image::load_from_memory(bytes)
        .ok()
        .and_then(|i| match_official_skin_name(&i.to_rgba8()))
        .unwrap_or(username);
    let safe = safe_filename_part(preferred);
    let mut dest = backup_dir.join(format!("{}.png", safe));
    let mut n = 2usize;
    while dest.exists() {
        dest = backup_dir.join(format!("{} {}.png", safe, n));
        n += 1;
    }
    tokio::fs::write(&dest, bytes).await.map_err(|e| e.to_string())?;
    if let Some(fname) = dest.file_name().and_then(|s| s.to_str()) {
        let _ = tokio::fs::write(backup_dir.join(".current"), fname).await;
    }
    Ok(dest)
}

fn is_png(p: &Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("png"))
        .unwrap_or(false)
}

/// Checks columns `x = 54..=55, y = 20..32` scaled for 64×64 or 128×128 HD skins (1:1 with WPF `SkinService.DetectSlim`).
fn detect_slim_from_texture(skin: &RgbaImage) -> bool {
    if skin.width() < 64 || skin.height() < 64 {
        return false;
    }
    let s = (skin.width() / 64).max(1);
    if skin.height() < 64 * s {
        return false;
    }
    let mut transparent = 0u32;
    let mut total = 0u32;
    for y in (20 * s)..(32 * s) {
        for x in (54 * s)..(56 * s) {
            total += 1;
            if skin.get_pixel(x, y)[3] < 10 {
                transparent += 1;
            }
        }
    }
    total > 0 && transparent * 100 >= total * 83
}

/// Renders a crisp 3D-angled (`-24°` yaw) software thumbnail (`96×144` RGBA) matching WPF `SkinPreview3D.RenderThumbnail`!
pub fn render_3d_thumbnail(skin: &RgbaImage, slim: bool) -> (u32, u32, Vec<u8>) {
    let w = 96u32;
    let h = 144u32;
    let mut img: RgbaImage = ImageBuffer::from_pixel(w, h, Rgba([0, 0, 0, 0]));
    let mut zbuf = vec![-1e9_f32; (w * h) as usize];

    let yaw: f32 = -0.42; // ~-24 deg 3/4 view matching WPF thumbnails
    let pitch: f32 = 0.08;
    let scale = 3.65_f32;
    let cx = w as f32 * 0.5;
    let cy = h as f32 * 0.51;
    let dist = 70.0_f32;
    let ts = (skin.width() / 64).max(1);
    let is_64 = skin.height() >= 64 * ts;
    let aw: u32 = if slim { 3 } else { 4 };
    let aw_f = aw as f32;
    let arm_x = 4.0 + aw_f * 0.5;

    let mut draw_box = |sz: [f32; 3], center: [f32; 3], ox: u32, oy: u32, uw: u32, uh: u32, ud: u32, overlay: bool| {
        let hw = sz[0] * 0.5;
        let hh = sz[1] * 0.5;
        let hd = sz[2] * 0.5;
        let faces: [([f32; 3], [f32; 3], [f32; 3], [f32; 3], u32, u32, u32, u32); 3] = [
            // Front (+Z)
            ([-hw, hh, hd], [hw, hh, hd], [-hw, -hh, hd], [0.0, 0.0, 1.0], ox + ud, oy + ud, uw, uh),
            // Left side (+X, viewer's right — visible at yaw=-0.42)
            ([hw, hh, hd], [hw, hh, -hd], [hw, -hh, hd], [1.0, 0.0, 0.0], ox + ud + uw, oy + ud, ud, uh),
            // Top (+Y)
            ([-hw, hh, -hd], [hw, hh, -hd], [-hw, hh, hd], [0.0, 1.0, 0.0], ox + ud, oy, uw, ud),
        ];

        for (tl, tr, bl, n, fu, fv, fw, fh) in faces {
            let shade = (0.72 + 0.28 * (n[0] * -0.2 + n[1] * 0.55 + n[2] * 0.80).max(0.0)).min(1.0);
            let sfu = fu * ts;
            let sfv = fv * ts;
            let sfw = fw * ts;
            let sfh = fh * ts;
            let sub = if ts > 1 { 2 } else { 4 };
            for ty in 0..sfh {
                for tx in 0..sfw {
                    let px = sfu + tx;
                    let py = sfv + ty;
                    if px >= skin.width() || py >= skin.height() { continue; }
                    let c = *skin.get_pixel(px, py);
                    if overlay && c[3] < 24 { continue; }
                    let u0 = tx as f32 / sfw as f32;
                    let v0 = ty as f32 / sfh as f32;
                    let u1 = (tx + 1) as f32 / sfw as f32;
                    let v1 = (ty + 1) as f32 / sfh as f32;

                    for sy in 0..sub {
                        for sx in 0..sub {
                            let u = u0 + (u1 - u0) * (sx as f32 + 0.5) / sub as f32;
                            let v = v0 + (v1 - v0) * (sy as f32 + 0.5) / sub as f32;
                            let wx = center[0] + tl[0] + (tr[0] - tl[0]) * u + (bl[0] - tl[0]) * v;
                            let wy = center[1] + tl[1] + (tr[1] - tl[1]) * u + (bl[1] - tl[1]) * v;
                            let wz = center[2] + tl[2] + (tr[2] - tl[2]) * u + (bl[2] - tl[2]) * v;
                            // Rotate yaw then pitch
                            let (syw, cyw) = yaw.sin_cos();
                            let rx = wx * cyw + wz * syw;
                            let rz0 = -wx * syw + wz * cyw;
                            let (sp, cp) = pitch.sin_cos();
                            let ry = wy * cp - rz0 * sp;
                            let rz = wy * sp + rz0 * cp + if overlay { 0.25 } else { 0.0 };
                            let persp = dist / (dist - rz).max(8.0);
                            let ix = (cx + rx * scale * persp).round() as i32;
                            let iy = (cy - ry * scale * persp).round() as i32;
                            if ix >= 0 && iy >= 0 && (ix as u32) < w && (iy as u32) < h {
                                let idx = (iy as u32 * w + ix as u32) as usize;
                                if rz >= zbuf[idx] {
                                    zbuf[idx] = rz;
                                    img.put_pixel(
                                        ix as u32,
                                        iy as u32,
                                        Rgba([
                                            (c[0] as f32 * shade).min(255.0) as u8,
                                            (c[1] as f32 * shade).min(255.0) as u8,
                                            (c[2] as f32 * shade).min(255.0) as u8,
                                            255,
                                        ]),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    };

    // Head + Hat
    draw_box([8.0, 8.0, 8.0], [0.0, 12.0, 0.0], 0, 0, 8, 8, 8, false);
    draw_box([8.55, 8.55, 8.55], [0.0, 12.0, 0.0], 32, 0, 8, 8, 8, true);
    // Body + Jacket
    draw_box([8.0, 12.0, 4.0], [0.0, 2.0, 0.0], 16, 16, 8, 12, 4, false);
    if is_64 { draw_box([8.45, 12.45, 4.45], [0.0, 2.0, 0.0], 16, 32, 8, 12, 4, true); }
    // Right Arm & Left Arm
    draw_box([aw_f, 12.0, 4.0], [-arm_x, 2.0, 0.0], 40, 16, aw, 12, 4, false);
    if is_64 { draw_box([aw_f + 0.45, 12.45, 4.45], [-arm_x, 2.0, 0.0], 40, 32, aw, 12, 4, true); }
    draw_box([aw_f, 12.0, 4.0], [arm_x, 2.0, 0.0], if is_64 { 32 } else { 40 }, if is_64 { 48 } else { 16 }, aw, 12, 4, false);
    if is_64 { draw_box([aw_f + 0.45, 12.45, 4.45], [arm_x, 2.0, 0.0], 48, 48, aw, 12, 4, true); }
    // Right Leg & Left Leg
    draw_box([4.0, 12.0, 4.0], [-2.0, -10.0, 0.0], 0, 16, 4, 12, 4, false);
    if is_64 { draw_box([4.4, 12.4, 4.4], [-2.0, -10.0, 0.0], 0, 32, 4, 12, 4, true); }
    draw_box([4.0, 12.0, 4.0], [2.0, -10.0, 0.0], if is_64 { 16 } else { 0 }, if is_64 { 48 } else { 16 }, 4, 12, 4, false);
    if is_64 { draw_box([4.4, 12.4, 4.4], [2.0, -10.0, 0.0], 0, 48, 4, 12, 4, true); }

    (w, h, img.into_raw())
}

/// Fetches any official Java Edition player's skin PNG by Minecraft username and saves it locally!
pub async fn fetch_skin_by_username(username: &str) -> Result<(String, bool), String> {
    let uname = username.trim();
    if uname.len() < 3
        || uname.len() > 16
        || !uname.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return Err("请输入有效的正版玩家名（3~16 位字母、数字或下划线）".into());
    }

    let client = build_http_client();
    // Step 1: Resolve UUID via Mojang official API (fallback to playerdb.co if rate-limited)
    let mut uuid = String::new();
    let mut canonical_name = uname.to_string();

    if let Ok(r) = client
        .get(format!("https://api.mojang.com/users/profiles/minecraft/{}", uname))
        .send()
        .await
    {
        if r.status().is_success() {
            if let Ok(v) = r.json::<Value>().await {
                if let Some(id) = v.get("id").and_then(|s| s.as_str()) {
                    uuid = id.replace('-', "");
                }
                if let Some(n) = v.get("name").and_then(|s| s.as_str()) {
                    canonical_name = n.to_string();
                }
            }
        }
    }
    if uuid.is_empty() {
        if let Ok(r) = client
            .get(format!("https://playerdb.co/api/player/minecraft/{}", uname))
            .send()
            .await
        {
            if r.status().is_success() {
                if let Ok(v) = r.json::<Value>().await {
                    if let Some(id) = v
                        .pointer("/data/player/raw_id")
                        .and_then(|s| s.as_str())
                    {
                        uuid = id.replace('-', "");
                    }
                    if let Some(n) = v
                        .pointer("/data/player/username")
                        .and_then(|s| s.as_str())
                    {
                        canonical_name = n.to_string();
                    }
                }
            }
        }
    }
    if uuid.len() != 32 || !uuid.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("未找到正版玩家「{}」或 UUID 无效，请检查拼写或稍后重试", uname));
    }

    // Step 2: Fetch signed texture profile from Mojang sessionserver
    let prof_url = format!(
        "https://sessionserver.mojang.com/session/minecraft/profile/{}",
        uuid
    );
    let prof_resp = client
        .get(&prof_url)
        .send()
        .await
        .map_err(|e| format!("拉取 Mojang 皮肤档案失败: {}", e))?;
    if !prof_resp.status().is_success() {
        return Err(format!("Mojang 皮肤档案接口返回 HTTP {}", prof_resp.status().as_u16()));
    }
    let prof_json: Value = prof_resp.json().await.map_err(|e| e.to_string())?;
    let tex_b64 = prof_json
        .get("properties")
        .and_then(|p| p.as_array())
        .and_then(|arr| {
            arr.iter()
                .find(|x| x.get("name").and_then(|n| n.as_str()) == Some("textures"))
        })
        .and_then(|x| x.get("value"))
        .and_then(|s| s.as_str())
        .ok_or_else(|| "该玩家档案不包含皮肤纹理信息".to_string())?;

    let tex_bytes = B64
        .decode(tex_b64)
        .map_err(|_| "解析 Mojang Base64 皮肤纹理失败".to_string())?;
    let tex_json: Value = serde_json::from_slice(&tex_bytes).map_err(|e| e.to_string())?;
    let skin_url = tex_json
        .pointer("/textures/SKIN/url")
        .and_then(|s| s.as_str())
        .ok_or_else(|| "该玩家当前使用的是默认皮肤".to_string())?;
    let is_slim = tex_json
        .pointer("/textures/SKIN/metadata/model")
        .and_then(|s| s.as_str())
        .map(|m| m.eq_ignore_ascii_case("slim"))
        .unwrap_or(false);

    // Step 3: Download PNG & validate dimensions before saving
    let png_resp = client
        .get(skin_url)
        .send()
        .await
        .map_err(|e| format!("下载皮肤 PNG 失败: {}", e))?;
    if !png_resp.status().is_success() {
        return Err(format!("下载皮肤 PNG 返回 HTTP {}", png_resp.status().as_u16()));
    }
    let png_bytes = png_resp.bytes().await.map_err(|e| e.to_string())?;
    if png_bytes.len() > 2 * 1024 * 1024 {
        return Err("皮肤文件超过 2 MB 大小上限".into());
    }
    let decoded = image::load_from_memory(&png_bytes).map_err(|_| "下载到的皮肤文件不是有效 PNG 图片".to_string())?;
    let (w, h) = (decoded.width(), decoded.height());
    if !matches!((w, h), (64, 64) | (64, 32) | (128, 128)) {
        return Err(format!("皮肤尺寸 {}×{} 不符合 Minecraft 标准 (64×64 / 64×32 / 128×128)", w, h));
    }

    let root = skins_root_dir();
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let base = safe_filename_part(&canonical_name);
    let mut final_stem = base.clone();
    let mut out_path = root.join(format!("{}.png", final_stem));
    let mut idx = 2u32;
    while out_path.exists() {
        final_stem = format!("{}_{}", base, idx);
        out_path = root.join(format!("{}.png", final_stem));
        idx += 1;
    }
    std::fs::write(&out_path, &png_bytes).map_err(|e| format!("保存皮肤文件失败: {}", e))?;

    Ok((final_stem, is_slim))
}
