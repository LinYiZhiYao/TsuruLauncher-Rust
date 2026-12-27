use crate::core::config::tsuru_local_cache_dir;
use crate::core::loader;
use crate::core::modrinth::build_download_client;
use crate::core::mojang;
use serde_json::Value;
use sha1::{Digest, Sha1};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentSubTab {
    Mods,
    ResourcePacks,
    ShaderPacks,
    Worlds,
    Screenshots,
    Logs,
}

impl ContentSubTab {
    pub fn label(self) -> &'static str {
        match self {
            Self::Mods => "模组",
            Self::ResourcePacks => "资源包",
            Self::ShaderPacks => "光影",
            Self::Worlds => "世界",
            Self::Screenshots => "截图",
            Self::Logs => "日志",
        }
    }

    pub fn folder_name(self) -> &'static str {
        match self {
            Self::Mods => "mods",
            Self::ResourcePacks => "resourcepacks",
            Self::ShaderPacks => "shaderpacks",
            Self::Worlds => "saves",
            Self::Screenshots => "screenshots",
            Self::Logs => "logs",
        }
    }
}

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct GenericContentItem {
    pub path: PathBuf,
    pub name: String,
    pub detail: String,
    pub disabled: bool,
    pub is_dir: bool,
}

/// Scans resourcepacks / shaderpacks / saves / screenshots / logs in `<game_dir>` (1:1 with WPF VersionSettingsPage 6 content sub-tabs!).
pub fn scan_generic_content(game_dir: &Path, sub: ContentSubTab) -> Vec<GenericContentItem> {
    let dir = game_dir.join(sub.folder_name());
    let Ok(rd) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut rows: Vec<(i64, GenericContentItem)> = Vec::new();
    for entry in rd.flatten() {
        let p = entry.path();
        let fname = p.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();
        if fname.starts_with('.') {
            continue;
        }
        let is_dir = p.is_dir();
        if sub == ContentSubTab::Worlds && !is_dir {
            continue;
        }
        let disabled = fname.to_ascii_lowercase().ends_with(".disabled");
        let meta = fs::metadata(&p).ok();
        let size_kb = meta.as_ref().map(|m| m.len() / 1024).unwrap_or(0);
        let ts = meta
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let date_str = chrono::DateTime::from_timestamp(ts, 0)
            .map(|dt| dt.with_timezone(&chrono::Local).format("%Y-%m-%d %H:%M").to_string())
            .unwrap_or_else(|| "-".into());
        let detail = if is_dir {
            format!("目录 · {}", date_str)
        } else {
            format!("{} KB · {}", size_kb.max(1), date_str)
        };
        rows.push((
            ts,
            GenericContentItem {
                path: p,
                name: fname,
                detail,
                disabled,
                is_dir,
            },
        ));
    }
    rows.sort_by(|a, b| b.0.cmp(&a.0));
    rows.into_iter().map(|(_, item)| item).collect()
}

#[derive(Debug, Clone, Serialize)]
pub struct ModJarInfo {
    pub path: PathBuf,
    pub file_name: String,
    pub mod_id: String,
    pub display_name: String,
    pub version: String,
    pub loader: String,
    pub game_versions: Vec<String>,
    pub disabled: bool,
    pub size_kb: u64,
    pub depends: Vec<String>,
    pub breaks: Vec<String>,
    pub provides: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ModAuditIssue {
    pub kind: String,        // "duplicate" | "missing_dep" | "conflict" | "loader_mismatch"
    pub severity: String,    // "error" | "warn"
    pub title: String,
    pub detail: String,
    pub action_label: Option<String>,
    pub action_path: Option<String>,
    pub search_query: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ModAuditReport {
    pub total_enabled: usize,
    pub error_count: usize,
    pub warn_count: usize,
    pub issues: Vec<ModAuditIssue>,
}

impl ModJarInfo {
    pub fn detail_line(&self) -> String {
        let mut parts = Vec::new();
        if !self.game_versions.is_empty() {
            parts.push(self.game_versions.iter().take(2).cloned().collect::<Vec<_>>().join("/"));
        }
        parts.push(self.loader.clone());
        if !self.version.is_empty() {
            parts.push(self.version.clone());
        }
        parts.push(format!("{} KB", self.size_kb.max(1)));
        parts.join(" · ")
    }
}

/// Scans `<game_dir>/mods` (plus fallback global `<mc_dir>/mods` if separate) for `.jar`, `.zip`, `.jar.disabled`.
pub fn scan_mods_dir(mods_dir: &Path) -> Vec<ModJarInfo> {
    let Ok(rd) = fs::read_dir(mods_dir) else {
        return Vec::new();
    };
    let mut list = Vec::new();
    for entry in rd.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let fname = p.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();
        let lower = fname.to_ascii_lowercase();
        let (is_mod, disabled) = if lower.ends_with(".jar") || lower.ends_with(".zip") {
            (true, false)
        } else if lower.ends_with(".jar.disabled") || lower.ends_with(".zip.disabled") {
            (true, true)
        } else {
            (false, false)
        };
        if is_mod {
            list.push(inspect_mod_jar(&p, disabled));
        }
    }
    list.sort_by(|a, b| {
        a.disabled
            .cmp(&b.disabled)
            .then_with(|| a.display_name.to_ascii_lowercase().cmp(&b.display_name.to_ascii_lowercase()))
    });
    list
}

pub fn inspect_mod_jar(jar_path: &Path, disabled: bool) -> ModJarInfo {
    let file_name = jar_path.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();
    let size_kb = fs::metadata(jar_path).map(|m| m.len() / 1024).unwrap_or(0);
    let mut info = ModJarInfo {
        path: jar_path.to_path_buf(),
        file_name: file_name.clone(),
        mod_id: String::new(),
        display_name: strip_mod_suffix(&file_name),
        version: String::new(),
        loader: "未知".into(),
        game_versions: Vec::new(),
        disabled,
        size_kb,
        depends: Vec::new(),
        breaks: Vec::new(),
        provides: Vec::new(),
    };

    if let Ok(file) = fs::File::open(jar_path) {
        if let Ok(mut zip) = zip::ZipArchive::new(file) {
            if let Some(txt) = read_zip_text(&mut zip, "fabric.mod.json") {
                parse_fabric_json(&txt, "Fabric", &mut info);
                return info;
            }
            if let Some(txt) = read_zip_text(&mut zip, "quilt.mod.json") {
                parse_quilt_json(&txt, &mut info);
                return info;
            }
            if let Some(txt) = read_zip_text(&mut zip, "META-INF/neoforge.mods.toml") {
                parse_mods_toml(&txt, &mut info);
                info.loader = "NeoForge".into();
                return info;
            }
            if let Some(txt) = read_zip_text(&mut zip, "META-INF/mods.toml") {
                parse_mods_toml(&txt, &mut info);
                return info;
            }
        }
    }

    let lower = file_name.to_ascii_lowercase();
    if lower.contains("fabric") { info.loader = "Fabric".into(); }
    else if lower.contains("neoforge") { info.loader = "NeoForge".into(); }
    else if lower.contains("forge") { info.loader = "Forge".into(); }
    else if lower.contains("quilt") { info.loader = "Quilt".into(); }

    // Extract MC version from filename (e.g. `1.20.1` or `26.3`)
    for tok in file_name.split(['-', '_', '+', ' ']) {
        let t = tok.trim_start_matches("mc");
        if t.chars().filter(|c| *c == '.').count() >= 1
            && t.chars().all(|c| c.is_ascii_digit() || c == '.')
            && (t.starts_with("1.") || t.starts_with("26."))
        {
            info.game_versions.push(t.to_string());
            break;
        }
    }
    info
}

fn read_zip_text(zip: &mut zip::ZipArchive<fs::File>, name: &str) -> Option<String> {
    let mut entry = zip.by_name(name).ok()?;
    let mut buf = String::new();
    entry.read_to_string(&mut buf).ok()?;
    Some(buf)
}

fn is_virtual_mod_id(id: &str) -> bool {
    matches!(
        id.to_ascii_lowercase().as_str(),
        "" | "minecraft" | "java" | "fabricloader" | "fabric-loader" | "forge" | "neoforge"
            | "quilt_loader" | "fmlcore" | "lowcodeloader" | "mclanguage" | "javafml" | "mixinextras"
    )
}

fn parse_fabric_json(txt: &str, loader: &str, info: &mut ModJarInfo) {
    info.loader = loader.into();
    if let Ok(v) = serde_json::from_str::<Value>(txt) {
        if let Some(id) = v.get("id").and_then(|s| s.as_str()) { info.mod_id = id.to_string(); }
        if let Some(name) = v.get("name").and_then(|s| s.as_str()) {
            if !name.trim().is_empty() { info.display_name = name.to_string(); }
        }
        if let Some(ver) = v.get("version").and_then(|s| s.as_str()) { info.version = ver.to_string(); }
        if let Some(deps) = v.get("depends").and_then(|d| d.as_object()) {
            for (k, val) in deps {
                if k == "minecraft" {
                    if let Some(s) = val.as_str() { info.game_versions.push(s.to_string()); }
                    else if let Some(arr) = val.as_array() {
                        for item in arr.iter().take(2) {
                            if let Some(s) = item.as_str() { info.game_versions.push(s.to_string()); }
                        }
                    }
                } else if !is_virtual_mod_id(k) {
                    info.depends.push(k.to_ascii_lowercase());
                }
            }
        }
        for key in ["breaks", "conflicts"] {
            if let Some(map) = v.get(key).and_then(|d| d.as_object()) {
                for k in map.keys() {
                    if !is_virtual_mod_id(k) && !info.breaks.iter().any(|b| b.eq_ignore_ascii_case(k)) {
                        info.breaks.push(k.to_ascii_lowercase());
                    }
                }
            }
        }
        if let Some(prov) = v.get("provides").and_then(|p| p.as_array()) {
            for item in prov {
                if let Some(s) = item.as_str() {
                    info.provides.push(s.to_ascii_lowercase());
                }
            }
        }
    }
}

fn parse_quilt_json(txt: &str, info: &mut ModJarInfo) {
    info.loader = "Quilt".into();
    if let Ok(v) = serde_json::from_str::<Value>(txt) {
        let ql = v.get("quilt_loader").unwrap_or(&v);
        if let Some(id) = ql.get("id").and_then(|s| s.as_str()) {
            info.mod_id = id.to_string();
        }
        if let Some(name) = ql
            .get("metadata")
            .and_then(|m| m.get("name"))
            .and_then(|s| s.as_str())
        {
            if !name.trim().is_empty() {
                info.display_name = name.to_string();
            }
        }
        if let Some(ver) = ql.get("version").and_then(|s| s.as_str()) {
            info.version = ver.to_string();
        }
        if let Some(deps) = ql.get("depends").and_then(|d| d.as_array()) {
            for dep in deps {
                let optional = dep.get("optional").and_then(|b| b.as_bool()).unwrap_or(false);
                if let Some(dep_id) = dep.get("id").and_then(|s| s.as_str()) {
                    if dep_id == "minecraft" {
                        if let Some(vs) = dep.get("versions").and_then(|x| x.as_str()) {
                            info.game_versions.push(vs.to_string());
                        }
                    } else if !optional && !is_virtual_mod_id(dep_id) {
                        info.depends.push(dep_id.to_ascii_lowercase());
                    }
                }
            }
        }
        if let Some(breaks) = ql.get("breaks").and_then(|b| b.as_array()) {
            for item in breaks {
                let id_opt = item.as_str().or_else(|| item.get("id").and_then(|s| s.as_str()));
                if let Some(bid) = id_opt {
                    if !is_virtual_mod_id(bid) {
                        info.breaks.push(bid.to_ascii_lowercase());
                    }
                }
            }
        }
    }
}

fn parse_mods_toml(txt: &str, info: &mut ModJarInfo) {
    let lower = txt.to_ascii_lowercase();
    info.loader = if lower.contains("neoforge") { "NeoForge".into() } else { "Forge".into() };
    let mut in_dep_block = false;
    let mut cur_dep_id = String::new();
    let mut cur_dep_mandatory = false;
    let flush_dep = |dep_id: &mut String, mandatory: &mut bool, info: &mut ModJarInfo| {
        if *mandatory && !dep_id.is_empty() && !is_virtual_mod_id(dep_id) && !dep_id.eq_ignore_ascii_case(&info.mod_id) {
            let low = dep_id.to_ascii_lowercase();
            if !info.depends.contains(&low) {
                info.depends.push(low);
            }
        }
        dep_id.clear();
        *mandatory = false;
    };
    for line in txt.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("[[dependencies.") {
            flush_dep(&mut cur_dep_id, &mut cur_dep_mandatory, info);
            in_dep_block = true;
            continue;
        }
        if trimmed.starts_with("[[mods]]") {
            flush_dep(&mut cur_dep_id, &mut cur_dep_mandatory, info);
            in_dep_block = false;
            continue;
        }
        if in_dep_block {
            if let Some(val) = extract_toml_str(trimmed, "modId") {
                cur_dep_id = val;
            } else if trimmed.starts_with("mandatory") {
                cur_dep_mandatory = trimmed.contains("true");
            } else if trimmed.starts_with("type") && trimmed.contains("required") {
                cur_dep_mandatory = true;
            } else if cur_dep_id == "minecraft" {
                if let Some(vr) = extract_toml_str(trimmed, "versionRange") {
                    info.game_versions.push(vr);
                }
            }
        } else if let Some(val) = extract_toml_str(trimmed, "displayName") {
            info.display_name = val;
        } else if let Some(val) = extract_toml_str(trimmed, "modId") {
            if info.mod_id.is_empty() && val != "forge" && val != "neoforge" && val != "minecraft" {
                info.mod_id = val;
            }
        } else if let Some(val) = extract_toml_str(trimmed, "version") {
            if info.version.is_empty() && !val.contains("${") { info.version = val; }
        }
    }
    flush_dep(&mut cur_dep_id, &mut cur_dep_mandatory, info);
}

/// Runs a full offline Mod health audit: duplicate IDs, loader mismatches, explicit conflicts, missing required dependencies.
pub fn audit_mods(mods: &[ModJarInfo], instance_loader: &str) -> ModAuditReport {
    use std::collections::{HashMap, HashSet};
    let enabled: Vec<&ModJarInfo> = mods.iter().filter(|m| !m.disabled).collect();
    let mut issues: Vec<ModAuditIssue> = Vec::new();
    let mut id_groups: HashMap<String, Vec<&ModJarInfo>> = HashMap::new();
    let mut present_ids: HashSet<String> = HashSet::new();

    for m in &enabled {
        let low = m.mod_id.trim().to_ascii_lowercase();
        if !low.is_empty() {
            id_groups.entry(low.clone()).or_default().push(m);
            present_ids.insert(low);
        }
        for p in &m.provides {
            present_ids.insert(p.to_ascii_lowercase());
        }
    }
    let has_fabric_api = present_ids.contains("fabric-api")
        || present_ids.contains("fabric")
        || present_ids.contains("quilted_fabric_api");

    // 1. Duplicate mod IDs
    for (id, group) in &id_groups {
        if group.len() > 1 {
            let names: Vec<String> = group.iter().map(|m| m.file_name.clone()).collect();
            let disable_target = group
                .last()
                .map(|m| m.path.to_string_lossy().to_string());
            issues.push(ModAuditIssue {
                kind: "duplicate".into(),
                severity: "error".into(),
                title: format!("检测到重复模组 ID：{}", id),
                detail: format!("共有 {} 个启用文件声明了相同 ID：{}", group.len(), names.join(" / ")),
                action_label: Some("禁用多余副本".into()),
                action_path: disable_target,
                search_query: None,
            });
        }
    }

    // 2. Loader mismatch
    let inst_l = instance_loader.trim().to_ascii_lowercase();
    if matches!(inst_l.as_str(), "fabric" | "forge" | "neoforge" | "quilt") {
        for m in &enabled {
            let ml = m.loader.trim().to_ascii_lowercase();
            let incompatible = match inst_l.as_str() {
                "fabric" => matches!(ml.as_str(), "forge" | "neoforge"),
                "quilt" => matches!(ml.as_str(), "forge" | "neoforge"),
                "forge" => matches!(ml.as_str(), "fabric" | "quilt"),
                "neoforge" => matches!(ml.as_str(), "fabric" | "quilt"),
                _ => false,
            };
            if incompatible {
                issues.push(ModAuditIssue {
                    kind: "loader_mismatch".into(),
                    severity: "error".into(),
                    title: format!("加载器不兼容：{}", m.display_name),
                    detail: format!("当前实例为 {}，但 {} 是 {} 模组，启动时可能会崩溃或被忽略。", instance_loader, m.file_name, m.loader),
                    action_label: Some("禁用此模组".into()),
                    action_path: Some(m.path.to_string_lossy().to_string()),
                    search_query: None,
                });
            }
        }
    }

    // 3. Explicit breaks / conflicts
    let mut seen_conflicts: HashSet<(String, String)> = HashSet::new();
    for m in &enabled {
        for b in &m.breaks {
            let blow = b.to_ascii_lowercase();
            if present_ids.contains(&blow) && blow != m.mod_id.to_ascii_lowercase() {
                let pair = if m.mod_id < blow {
                    (m.mod_id.clone(), blow.clone())
                } else {
                    (blow.clone(), m.mod_id.clone())
                };
                if seen_conflicts.insert(pair) {
                    issues.push(ModAuditIssue {
                        kind: "conflict".into(),
                        severity: "error".into(),
                        title: format!("显式冲突：{} 与 {}", m.display_name, b),
                        detail: format!("{} 声明与模组 {} 互斥（breaks/conflicts），同时启用可能导致崩溃。", m.display_name, b),
                        action_label: Some("禁用此模组".into()),
                        action_path: Some(m.path.to_string_lossy().to_string()),
                        search_query: None,
                    });
                }
            }
        }
    }

    // 4. Missing required dependencies
    let mut missing_map: HashMap<String, Vec<String>> = HashMap::new();
    for m in &enabled {
        for dep in &m.depends {
            let dlow = dep.to_ascii_lowercase();
            if is_virtual_mod_id(&dlow) || present_ids.contains(&dlow) {
                continue;
            }
            if has_fabric_api && (dlow == "fabric" || dlow == "fabric-api" || dlow.starts_with("fabric-")) {
                continue;
            }
            missing_map
                .entry(dlow)
                .or_default()
                .push(m.display_name.clone());
        }
    }
    for (dep_id, requirers) in missing_map {
        let search = if dep_id == "fabric" || dep_id.starts_with("fabric-") {
            "fabric-api".to_string()
        } else {
            dep_id.clone()
        };
        issues.push(ModAuditIssue {
            kind: "missing_dep".into(),
            severity: "warn".into(),
            title: format!("可能缺少前置依赖：{}", dep_id),
            detail: format!("以下模组声明需要 {}：{}", dep_id, requirers.into_iter().take(4).collect::<Vec<_>>().join("、")),
            action_label: Some("去资源站搜索安装".into()),
            action_path: None,
            search_query: Some(search),
        });
    }

    issues.sort_by(|a, b| {
        let rank = |s: &str| if s == "error" { 0 } else { 1 };
        rank(&a.severity).cmp(&rank(&b.severity)).then_with(|| a.title.cmp(&b.title))
    });
    let error_count = issues.iter().filter(|i| i.severity == "error").count();
    let warn_count = issues.iter().filter(|i| i.severity != "error").count();

    ModAuditReport {
        total_enabled: enabled.len(),
        error_count,
        warn_count,
        issues,
    }
}

fn extract_toml_str(line: &str, key: &str) -> Option<String> {
    if !line.starts_with(key) { return None; }
    let eq = line.find('=')?;
    let val = line[eq + 1..].trim().trim_matches('"').trim_matches('\'');
    if val.is_empty() { None } else { Some(val.to_string()) }
}

fn strip_mod_suffix(name: &str) -> String {
    name.trim_end_matches(".disabled")
        .trim_end_matches(".jar")
        .trim_end_matches(".zip")
        .to_string()
}

pub fn toggle_mod_enabled(path: &Path) -> Result<PathBuf, String> {
    let name = path.file_name().and_then(|s| s.to_str()).ok_or("无效路径")?;
    let new_name = if name.to_ascii_lowercase().ends_with(".disabled") {
        name[..name.len() - 9].to_string()
    } else {
        format!("{}.disabled", name)
    };
    let dest = path.with_file_name(new_name);
    fs::rename(path, &dest).map_err(|e| format!("切换状态失败: {}", e))?;
    Ok(dest)
}

pub fn delete_content_path(path: &Path) -> Result<(), String> {
    if path.is_dir() {
        fs::remove_dir_all(path).map_err(|e| format!("删除目录失败: {}", e))
    } else {
        fs::remove_file(path).map_err(|e| format!("删除文件失败: {}", e))
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SavedWorld {
    pub folder_name: String,
    pub path: PathBuf,
    pub modified_label: String,
    pub size_mb: f64,
}

pub fn scan_recent_worlds(game_dir: &Path) -> Vec<SavedWorld> {
    let saves_dir = game_dir.join("saves");
    let Ok(rd) = fs::read_dir(&saves_dir) else { return Vec::new(); };
    let mut rows: Vec<(i64, SavedWorld)> = Vec::new();
    for entry in rd.flatten() {
        let p = entry.path();
        if !p.is_dir() || !p.join("level.dat").is_file() { continue; }
        let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("World").to_string();
        let ts = fs::metadata(p.join("level.dat"))
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let modified_label = chrono::DateTime::from_timestamp(ts, 0)
            .map(|dt| dt.with_timezone(&chrono::Local).format("%m-%d %H:%M").to_string())
            .unwrap_or_else(|| "未知".into());
        let bytes: u64 = WalkDir::new(&p)
            .max_depth(2)
            .into_iter()
            .flatten()
            .filter_map(|e| e.metadata().ok().map(|m| m.len()))
            .sum();
        rows.push((ts, SavedWorld { folder_name: name, path: p, modified_label, size_mb: bytes as f64 / (1024.0 * 1024.0) }));
    }
    rows.sort_by(|a, b| b.0.cmp(&a.0));
    rows.into_iter().take(6).map(|(_, w)| w).collect()
}

fn safe_rel_path(raw: &str) -> Option<PathBuf> {
    let normalized = raw.replace('\\', "/");
    let mut out = PathBuf::new();
    for comp in Path::new(&normalized).components() {
        match comp {
            std::path::Component::Normal(seg) => out.push(seg),
            std::path::Component::CurDir => {}
            _ => return None,
        }
    }
    if out.as_os_str().is_empty() { None } else { Some(out) }
}

pub fn clone_instance(mc_dir: &Path, src_id: &str, new_id: &str) -> Result<String, String> {
    let clean_src = mojang::sanitize_instance_id(src_id)?;
    let clean = mojang::sanitize_instance_id(new_id)?;
    let versions_dir = mc_dir.join("versions");
    let src_dir = versions_dir.join(&clean_src);
    let dst_dir = versions_dir.join(&clean);
    if !src_dir.is_dir() { return Err("源实例目录不存在".into()); }
    if dst_dir.exists() { return Err(format!("目标实例 {} 已存在", clean)); }
    for entry in WalkDir::new(&src_dir).into_iter().flatten() {
        let rel = entry.path().strip_prefix(&src_dir).map_err(|e| e.to_string())?;
        let target = dst_dir.join(rel);
        if entry.file_type().is_dir() {
            fs::create_dir_all(&target).map_err(|e| e.to_string())?;
        } else {
            if let Some(parent) = target.parent() { let _ = fs::create_dir_all(parent); }
            fs::copy(entry.path(), &target).map_err(|e| e.to_string())?;
        }
    }
    let old_json = dst_dir.join(format!("{}.json", clean_src));
    let new_json = dst_dir.join(format!("{}.json", clean));
    if old_json.is_file() {
        if let Ok(raw) = fs::read_to_string(&old_json) {
            if let Ok(mut v) = serde_json::from_str::<Value>(&raw) {
                if let Some(o) = v.as_object_mut() {
                    if !o.contains_key("inheritsFrom") && !o.contains_key("tsuru_mc_version") {
                        o.insert("tsuru_mc_version".into(), Value::String(clean_src.clone()));
                    }
                    o.insert("id".into(), Value::String(clean.clone()));
                }
                let _ = fs::write(&new_json, serde_json::to_string_pretty(&v).unwrap_or(raw));
                let _ = fs::remove_file(&old_json);
            }
        }
    }
    let old_jar = dst_dir.join(format!("{}.jar", clean_src));
    if old_jar.is_file() { let _ = fs::rename(&old_jar, dst_dir.join(format!("{}.jar", clean))); }
    Ok(clean)
}

pub fn delete_instance(mc_dir: &Path, instance_id: &str) -> Result<(), String> {
    let clean = mojang::sanitize_instance_id(instance_id)?;
    let dir = mc_dir.join("versions").join(&clean);
    if !dir.is_dir() { return Err("实例目录不存在".into()); }
    fs::remove_dir_all(&dir).map_err(|e| format!("删除实例失败: {}", e))
}

/// Full `.mrpack` importer (1:1 with WPF `ModpackService`): installs Fabric/Quilt/Forge/NeoForge/Vanilla from `dependencies`,
/// avoids directory collisions, extracts overrides with strict Component::Normal Zip Slip guard, and downloads client files concurrently with SHA-1!
pub async fn import_mrpack(mrpack_path: &Path, mc_dir: &Path, prefer_mcim: bool, java_path: Option<&Path>) -> Result<(String, usize), String> {
    let file = fs::File::open(mrpack_path).map_err(|e| format!("打开整合包失败: {}", e))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| format!("无效的 .mrpack 压缩包: {}", e))?;

    let index_text = read_zip_text(&mut zip, "modrinth.index.json")
        .ok_or("整合包缺少 modrinth.index.json")?;
    let index: Value = serde_json::from_str(&index_text).map_err(|e| e.to_string())?;
    let raw_name: String = index
        .get("name")
        .and_then(|s| s.as_str())
        .unwrap_or("Imported-Modpack")
        .chars()
        .map(|c| if "\\/:*?\"<>|".contains(c) { '_' } else { c })
        .collect();
    let base_name = mojang::sanitize_instance_id(&raw_name).unwrap_or_else(|_| "Imported-Modpack".into());

    let mut pack_name = base_name.clone();
    if mc_dir.join("versions").join(&pack_name).exists() {
        pack_name = format!("{}-{}", base_name, chrono::Local::now().format("%m%d-%H%M"));
    }

    let dest_dir = mc_dir.join("versions").join(&pack_name);
    fs::create_dir_all(&dest_dir).map_err(|e| e.to_string())?;
    let _ = fs::write(dest_dir.join("modrinth.index.json"), &index_text);

    // 1. Resolve Minecraft + Loader (Fabric / Quilt / Forge / NeoForge / Vanilla) and generate `<pack_name>.json`!
    if let Some(deps) = index.get("dependencies").and_then(|d| d.as_object()) {
        if let Some(mc_ver) = deps.get("minecraft").and_then(|s| s.as_str()) {
            let manifest = mojang::fetch_version_manifest(prefer_mcim).await?;
            if let Some(mv) = manifest.into_iter().find(|m| m.id == mc_ver) {
                if let Some(fab_ver) = deps.get("fabric-loader").and_then(|s| s.as_str()) {
                    loader::install_fabric_instance(&mv, fab_ver, &pack_name, mc_dir, prefer_mcim).await?;
                } else if let Some(quilt_ver) = deps.get("quilt-loader").and_then(|s| s.as_str()) {
                    loader::install_quilt_instance(&mv, quilt_ver, &pack_name, mc_dir, prefer_mcim).await?;
                } else if let Some(forge_ver) = deps.get("forge").and_then(|s| s.as_str()) {
                    let jp = java_path.ok_or("导入 Forge 整合包需要先配置本机 Java")?;
                    loader::install_forge_instance(&mv, forge_ver, &pack_name, mc_dir, jp, prefer_mcim).await?;
                } else if let Some(nf_ver) = deps.get("neoforge").and_then(|s| s.as_str()) {
                    let jp = java_path.ok_or("导入 NeoForge 整合包需要先配置本机 Java")?;
                    loader::install_neoforge_instance(&mv, nf_ver, &pack_name, mc_dir, jp, prefer_mcim).await?;
                } else {
                    mojang::install_vanilla_version(&mv, mc_dir, prefer_mcim, &pack_name).await?;
                }
            }
        }
    }

    // 2. Extract overrides/ and client-overrides/ with strict Component::Normal Zip Slip protection
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        let name = entry.name().to_string();
        let rel = name
            .strip_prefix("overrides/")
            .or_else(|| name.strip_prefix("client-overrides/"));
        if let Some(rel_path) = rel {
            if entry.is_dir() { continue; }
            let Some(clean_rel) = safe_rel_path(rel_path) else { continue };
            let out_path = dest_dir.join(clean_rel);
            if let Some(parent) = out_path.parent() { let _ = fs::create_dir_all(parent); }
            if let Ok(mut out) = fs::File::create(&out_path) { let _ = std::io::copy(&mut entry, &mut out); }
        }
    }

    // 3. Download client files in 8-way concurrent batches with SHA-1 verification + long-timeout download client
    let mut downloads: Vec<(PathBuf, Vec<String>, String)> = Vec::new();
    if let Some(files) = index.get("files").and_then(|f| f.as_array()) {
        for f in files {
            let client_env = f.get("env").and_then(|e| e.get("client")).and_then(|s| s.as_str()).unwrap_or("required");
            if client_env == "unsupported" { continue; }
            let Some(rel) = f.get("path").and_then(|p| p.as_str()) else { continue };
            let Some(clean_rel) = safe_rel_path(rel) else { continue };
            let sha1 = f.get("hashes").and_then(|h| h.get("sha1")).and_then(|s| s.as_str()).unwrap_or("").to_string();
            let urls: Vec<String> = f
                .get("downloads")
                .and_then(|d| d.as_array())
                .map(|arr| arr.iter().filter_map(|u| u.as_str().map(|s| s.to_string())).collect())
                .unwrap_or_default();
            if !urls.is_empty() {
                downloads.push((dest_dir.join(clean_rel), urls, sha1));
            }
        }
    }

    let client = build_download_client();
    let mut ok_count = 0usize;
    for batch in downloads.chunks(8) {
        let mut handles = Vec::new();
        for (out_path, urls, expected_sha1) in batch {
            let c = client.clone();
            let op = out_path.clone();
            let us = urls.clone();
            let sha = expected_sha1.clone();
            handles.push(tokio::spawn(async move {
                if let Some(parent) = op.parent() { let _ = tokio::fs::create_dir_all(parent).await; }
                for u in us {
                    let first = if prefer_mcim { u.replace("https://cdn.modrinth.com", "https://mod.mcimirror.top") } else { u.clone() };
                    for cand in [first.as_str(), u.as_str()] {
                        if let Ok(resp) = c.get(cand).send().await {
                            if resp.status().is_success() {
                                if let Ok(bytes) = resp.bytes().await {
                                    if !sha.is_empty() {
                                        let actual = hex::encode(Sha1::digest(&bytes));
                                        if !actual.eq_ignore_ascii_case(&sha) { continue; }
                                    }
                                    if tokio::fs::write(&op, &bytes).await.is_ok() {
                                        return true;
                                    }
                                }
                            }
                        }
                    }
                }
                false
            }));
        }
        for h in handles {
            if let Ok(true) = h.await { ok_count += 1; }
        }
    }

    Ok((pack_name, ok_count))
}

/// Aligns cache path with WPF `DiskCacheService` (`%LOCALAPPDATA%\TsuruLauncher\cache`).
pub fn disk_cache_size_bytes() -> u64 {
    let cache_dir = tsuru_local_cache_dir();
    if !cache_dir.is_dir() { return 0; }
    WalkDir::new(&cache_dir)
        .into_iter()
        .flatten()
        .filter_map(|e| e.metadata().ok().map(|m| if m.is_file() { m.len() } else { 0 }))
        .sum()
}

pub fn clear_disk_cache() -> Result<u64, String> {
    let freed = disk_cache_size_bytes();
    let cache_dir = tsuru_local_cache_dir();
    if cache_dir.is_dir() {
        fs::remove_dir_all(&cache_dir).map_err(|e| e.to_string())?;
    }
    Ok(freed)
}
