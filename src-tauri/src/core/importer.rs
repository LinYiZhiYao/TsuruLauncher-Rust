use crate::core::mods;
use serde::Serialize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize)]
pub struct ExternalProfile {
    pub id: String,
    pub source: String, // "Prism Launcher" | "MultiMC" | "Modrinth App" | "自定义目录"
    pub name: String,
    pub mc_version: String,
    pub loader: String,
    pub game_dir: String,
    pub mod_count: usize,
    pub world_count: usize,
    pub size_mb: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportSummary {
    pub mods_copied: usize,
    pub worlds_copied: usize,
    pub packs_copied: usize,
    pub configs_copied: usize,
    pub options_copied: bool,
}

fn dir_size_bytes(dir: &Path) -> u64 {
    if !dir.is_dir() {
        return 0;
    }
    WalkDir::new(dir)
        .max_depth(6)
        .into_iter()
        .flatten()
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.metadata().ok().map(|m| m.len()))
        .sum()
}

fn count_subdirs(dir: &Path) -> usize {
    if !dir.is_dir() {
        return 0;
    }
    fs::read_dir(dir)
        .map(|rd| rd.flatten().filter(|e| e.path().is_dir()).count())
        .unwrap_or(0)
}

fn count_mods(dir: &Path) -> usize {
    if !dir.is_dir() {
        return 0;
    }
    mods::scan_mods_dir(dir).len()
}

fn parse_ini_kv(path: &Path) -> HashMap<String, String> {
    let mut map = HashMap::new();
    if let Ok(txt) = fs::read_to_string(path) {
        for line in txt.lines() {
            if let Some((k, v)) = line.split_once('=') {
                map.insert(k.trim().to_string(), v.trim().to_string());
            }
        }
    }
    map
}

fn parse_mmc_pack_meta(inst_root: &Path) -> (String, String) {
    let mut mc_ver = String::new();
    let mut loader = "Vanilla".to_string();
    let pack_path = inst_root.join("mmc-pack.json");
    if let Ok(txt) = fs::read_to_string(&pack_path) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt) {
            if let Some(comps) = v.get("components").and_then(|c| c.as_array()) {
                for c in comps {
                    let uid = c.get("uid").and_then(|s| s.as_str()).unwrap_or("");
                    let ver = c.get("version").and_then(|s| s.as_str()).unwrap_or("");
                    match uid {
                        "net.minecraft" => mc_ver = ver.to_string(),
                        "net.fabricmc.fabric-loader" => loader = "Fabric".into(),
                        "org.quiltmc.quilt-loader" => loader = "Quilt".into(),
                        "net.neoforged" => loader = "NeoForge".into(),
                        "net.minecraftforge" => loader = "Forge".into(),
                        _ => {}
                    }
                }
            }
        }
    }
    (mc_ver, loader)
}

fn scan_prism_like(base_dir: &Path, source: &str, out: &mut Vec<ExternalProfile>) {
    let insts_dir = base_dir.join("instances");
    if !insts_dir.is_dir() {
        return;
    }
    if let Ok(rd) = fs::read_dir(&insts_dir) {
        for entry in rd.flatten() {
            let p = entry.path();
            if !p.is_dir() {
                continue;
            }
            let cfg_file = p.join("instance.cfg");
            let game_dir = if p.join("minecraft").is_dir() {
                p.join("minecraft")
            } else if p.join(".minecraft").is_dir() {
                p.join(".minecraft")
            } else {
                continue;
            };
            let folder_name = p
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("Instance")
                .to_string();
            let kv = parse_ini_kv(&cfg_file);
            let name = kv
                .get("name")
                .cloned()
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| folder_name.clone());
            let (mc_ver, loader) = parse_mmc_pack_meta(&p);
            let mod_count = count_mods(&game_dir.join("mods"));
            let world_count = count_subdirs(&game_dir.join("saves"));
            let bytes = dir_size_bytes(&game_dir);
            out.push(ExternalProfile {
                id: format!("{}::{}", source, folder_name),
                source: source.to_string(),
                name,
                mc_version: if mc_ver.is_empty() { "未知".into() } else { mc_ver },
                loader,
                game_dir: game_dir.to_string_lossy().to_string(),
                mod_count,
                world_count,
                size_mb: (bytes as f64) / (1024.0 * 1024.0),
            });
        }
    }
}

fn scan_modrinth_app(base_dir: &Path, out: &mut Vec<ExternalProfile>) {
    let profs_dir = base_dir.join("profiles");
    if !profs_dir.is_dir() {
        return;
    }
    if let Ok(rd) = fs::read_dir(&profs_dir) {
        for entry in rd.flatten() {
            let p = entry.path();
            if !p.is_dir() {
                continue;
            }
            let folder_name = p
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("Profile")
                .to_string();
            let mut name = folder_name.clone();
            let mut mc_ver = "未知".to_string();
            let mut loader = "Vanilla".to_string();
            if let Ok(txt) = fs::read_to_string(p.join("profile.json")) {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt) {
                    if let Some(n) = v.pointer("/metadata/name").and_then(|s| s.as_str()) {
                        if !n.is_empty() { name = n.to_string(); }
                    }
                    if let Some(mv) = v.pointer("/metadata/game_version").and_then(|s| s.as_str()) {
                        mc_ver = mv.to_string();
                    }
                    if let Some(ld) = v.pointer("/metadata/loader").and_then(|s| s.as_str()) {
                        loader = match ld.to_ascii_lowercase().as_str() {
                            "fabric" => "Fabric".into(),
                            "forge" => "Forge".into(),
                            "neoforge" => "NeoForge".into(),
                            "quilt" => "Quilt".into(),
                            _ => "Vanilla".into(),
                        };
                    }
                }
            }
            let mod_count = count_mods(&p.join("mods"));
            let world_count = count_subdirs(&p.join("saves"));
            let bytes = dir_size_bytes(&p);
            out.push(ExternalProfile {
                id: format!("ModrinthApp::{}", folder_name),
                source: "Modrinth App".into(),
                name,
                mc_version: mc_ver,
                loader,
                game_dir: p.to_string_lossy().to_string(),
                mod_count,
                world_count,
                size_mb: (bytes as f64) / (1024.0 * 1024.0),
            });
        }
    }
}

/// Auto-discovers external Minecraft launcher profiles (Prism Launcher, MultiMC, Modrinth App).
pub fn discover_external_profiles() -> Vec<ExternalProfile> {
    let mut out = Vec::new();
    if let Some(roaming) = dirs::config_dir() {
        scan_prism_like(&roaming.join("PrismLauncher"), "Prism Launcher", &mut out);
        scan_prism_like(&roaming.join("MultiMC"), "MultiMC", &mut out);
        scan_modrinth_app(&roaming.join("ModrinthApp"), &mut out);
        scan_modrinth_app(&roaming.join("com.modrinth.theseus"), &mut out);
    }
    out.sort_by(|a, b| b.mod_count.cmp(&a.mod_count).then_with(|| a.name.cmp(&b.name)));
    out
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> usize {
    if !src.is_dir() {
        return 0;
    }
    let _ = fs::create_dir_all(dst);
    let mut copied = 0usize;
    for entry in WalkDir::new(src).into_iter().flatten() {
        let sp = entry.path();
        let Ok(rel) = sp.strip_prefix(src) else { continue };
        let tp = dst.join(rel);
        if entry.file_type().is_dir() {
            let _ = fs::create_dir_all(&tp);
        } else if entry.file_type().is_file() {
            if let Some(par) = tp.parent() {
                let _ = fs::create_dir_all(par);
            }
            if fs::copy(sp, &tp).is_ok() {
                copied += 1;
            }
        }
    }
    copied
}

/// Safely imports selected content (`mods`, `saves`, `resourcepacks`, `shaderpacks`, `config`, `options.txt`)
/// from an external launcher profile folder into a Tsuru target instance directory (never overwrites existing worlds!).
pub fn import_from_external_dir(
    src_game_dir: &Path,
    dst_game_dir: &Path,
    include_mods: bool,
    include_worlds: bool,
    include_packs: bool,
    include_configs: bool,
) -> Result<ImportSummary, String> {
    if !src_game_dir.is_dir() {
        return Err("源实例目录不存在".into());
    }
    if src_game_dir.canonicalize().ok() == dst_game_dir.canonicalize().ok() {
        return Err("源目录与目标实例目录相同，无需导入".into());
    }
    fs::create_dir_all(dst_game_dir).map_err(|e| e.to_string())?;

    let mut mods_copied = 0usize;
    let mut worlds_copied = 0usize;
    let mut packs_copied = 0usize;
    let mut configs_copied = 0usize;
    let mut options_copied = false;

    if include_mods {
        let sm = src_game_dir.join("mods");
        let dm = dst_game_dir.join("mods");
        if sm.is_dir() {
            let _ = fs::create_dir_all(&dm);
            if let Ok(rd) = fs::read_dir(&sm) {
                for e in rd.flatten() {
                    let p = e.path();
                    if p.is_file() {
                        if let Some(fnm) = p.file_name() {
                            if fs::copy(&p, dm.join(fnm)).is_ok() {
                                mods_copied += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    if include_worlds {
        let sw = src_game_dir.join("saves");
        let dw = dst_game_dir.join("saves");
        if sw.is_dir() {
            let _ = fs::create_dir_all(&dw);
            if let Ok(rd) = fs::read_dir(&sw) {
                for e in rd.flatten() {
                    let p = e.path();
                    if !p.is_dir() {
                        continue;
                    }
                    let base_name = p.file_name().and_then(|s| s.to_str()).unwrap_or("World");
                    let mut target = dw.join(base_name);
                    let mut suffix = 1u32;
                    while target.exists() {
                        target = if suffix == 1 {
                            dw.join(format!("{}-imported", base_name))
                        } else {
                            dw.join(format!("{}-imported-{}", base_name, suffix))
                        };
                        suffix += 1;
                    }
                    if copy_dir_recursive(&p, &target) > 0 {
                        worlds_copied += 1;
                    }
                }
            }
        }
    }

    if include_packs {
        for sub in ["resourcepacks", "shaderpacks"] {
            let sp = src_game_dir.join(sub);
            let dp = dst_game_dir.join(sub);
            if sp.is_dir() {
                let _ = fs::create_dir_all(&dp);
                if let Ok(rd) = fs::read_dir(&sp) {
                    for e in rd.flatten() {
                        let p = e.path();
                        if let Some(fnm) = p.file_name() {
                            if p.is_file() && fs::copy(&p, dp.join(fnm)).is_ok() {
                                packs_copied += 1;
                            } else if p.is_dir() && copy_dir_recursive(&p, &dp.join(fnm)) > 0 {
                                packs_copied += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    if include_configs {
        configs_copied = copy_dir_recursive(&src_game_dir.join("config"), &dst_game_dir.join("config"));
        let src_opt = src_game_dir.join("options.txt");
        let dst_opt = dst_game_dir.join("options.txt");
        if src_opt.is_file() && !dst_opt.exists() && fs::copy(&src_opt, &dst_opt).is_ok() {
            options_copied = true;
        }
    }

    Ok(ImportSummary {
        mods_copied,
        worlds_copied,
        packs_copied,
        configs_copied,
        options_copied,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn imports_mods_and_safely_renames_colliding_world() {
        let ts = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = PathBuf::from(std::env::temp_dir()).join(format!("tsuru_imp_{}", ts));
        let src = root.join("prism_inst");
        let dst = root.join("tsuru_inst");
        fs::create_dir_all(src.join("mods")).unwrap();
        fs::create_dir_all(src.join("saves").join("MyWorld")).unwrap();
        fs::create_dir_all(dst.join("saves").join("MyWorld")).unwrap();
        fs::write(src.join("mods").join("sodium.jar"), b"jar").unwrap();
        fs::write(src.join("saves").join("MyWorld").join("level.dat"), b"nbt").unwrap();
        fs::write(dst.join("saves").join("MyWorld").join("level.dat"), b"existing").unwrap();

        let sum = import_from_external_dir(&src, &dst, true, true, false, false).unwrap();
        assert_eq!(sum.mods_copied, 1);
        assert_eq!(sum.worlds_copied, 1);
        assert!(dst.join("mods").join("sodium.jar").is_file());
        // Must NEVER overwrite existing world!
        assert_eq!(fs::read(dst.join("saves").join("MyWorld").join("level.dat")).unwrap(), b"existing");
        assert!(dst.join("saves").join("MyWorld-imported").join("level.dat").is_file());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn scans_prism_instance_metadata() {
        let ts = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = PathBuf::from(std::env::temp_dir()).join(format!("tsuru_prism_{}", ts));
        let inst = root.join("instances").join("fabulously");
        fs::create_dir_all(inst.join("minecraft").join("mods")).unwrap();
        fs::write(inst.join("instance.cfg"), "name=Fabulously Optimized\n").unwrap();
        fs::write(
            inst.join("mmc-pack.json"),
            r#"{"components":[{"uid":"net.minecraft","version":"1.21.4"},{"uid":"net.fabricmc.fabric-loader","version":"0.16.10"}]}"#,
        )
        .unwrap();
        fs::write(inst.join("minecraft").join("mods").join("a.jar"), b"x").unwrap();

        let mut list = Vec::new();
        scan_prism_like(&root, "Prism Launcher", &mut list);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "Fabulously Optimized");
        assert_eq!(list[0].mc_version, "1.21.4");
        assert_eq!(list[0].loader, "Fabric");
        assert_eq!(list[0].mod_count, 1);
        let _ = fs::remove_dir_all(&root);
    }
}
