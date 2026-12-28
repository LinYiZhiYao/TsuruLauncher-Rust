use crate::core::modrinth::{build_http_client, ProjectKind};
use crate::core::mods;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use flate2::Compression;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha1::{Digest, Sha1};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{Read, Write};
use std::path::Path;

const SHARE_PREFIX: &str = "TSURU-MODS-";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShareModEntry {
    pub pid: String,
    #[serde(default)]
    pub vid: String,
    pub name: String,
    #[serde(default = "default_kind")]
    pub kind: String, // "mod" | "shader" | "resourcepack"
}

fn default_kind() -> String {
    "mod".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceSharePayload {
    pub v: u8,
    pub name: String,
    pub mc: String,
    pub loader: String,
    pub ram_mb: u32,
    pub mods: Vec<ShareModEntry>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ShareExportResult {
    pub code: String,
    pub resolved_count: usize,
    pub total_jars: usize,
    pub skipped_names: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ShareCodePreview {
    pub valid: bool,
    pub name: String,
    pub mc_version: String,
    pub loader: String,
    pub ram_mb: u32,
    pub mod_count: usize,
    pub mods: Vec<ShareModEntry>,
    pub error: Option<String>,
}

pub fn encode_share_code(payload: &InstanceSharePayload) -> Result<String, String> {
    let raw = serde_json::to_vec(payload).map_err(|e| e.to_string())?;
    let mut enc = DeflateEncoder::new(Vec::new(), Compression::best());
    enc.write_all(&raw).map_err(|e| e.to_string())?;
    let comp = enc.finish().map_err(|e| e.to_string())?;
    Ok(format!("{}{}", SHARE_PREFIX, URL_SAFE_NO_PAD.encode(comp)))
}

pub fn decode_share_code(code: &str) -> Result<InstanceSharePayload, String> {
    let trimmed = code.trim();
    let b64 = trimmed
        .strip_prefix(SHARE_PREFIX)
        .ok_or_else(|| "分享码必须以 TSURU-MODS- 开头".to_string())?;
    let comp = URL_SAFE_NO_PAD
        .decode(b64)
        .map_err(|_| "分享码 Base64 解码失败，请确认复制完整".to_string())?;
    let mut dec = DeflateDecoder::new(&comp[..]);
    let mut out = Vec::new();
    dec.read_to_end(&mut out)
        .map_err(|_| "分享码解压失败，内容可能已损坏或截断".to_string())?;
    let payload: InstanceSharePayload =
        serde_json::from_slice(&out).map_err(|_| "分享码 JSON 格式无效".to_string())?;
    Ok(payload)
}

pub fn preview_share_code(code: &str) -> ShareCodePreview {
    match decode_share_code(code) {
        Ok(p) => ShareCodePreview {
            valid: true,
            name: p.name,
            mc_version: p.mc,
            loader: p.loader,
            ram_mb: p.ram_mb,
            mod_count: p.mods.len(),
            mods: p.mods,
            error: None,
        },
        Err(e) => ShareCodePreview {
            valid: false,
            name: String::new(),
            mc_version: String::new(),
            loader: String::new(),
            ram_mb: 0,
            mod_count: 0,
            mods: Vec::new(),
            error: Some(e),
        },
    }
}

/// Resolves enabled `.jar` files in `mods_dir` against Modrinth `/v2/version_files` (single batch POST)
/// and compresses them into a copy-pasteable `TSURU-MODS-...` code!
pub async fn export_instance_share_code(
    inst_id: &str,
    mc_version: &str,
    loader: &str,
    ram_mb: u32,
    mods_dir: &Path,
    prefer_mcim: bool,
) -> Result<ShareExportResult, String> {
    let mut hash_to_name: HashMap<String, String> = HashMap::new();
    let meta_map: HashMap<String, String> = mods::scan_mods_dir(mods_dir)
        .into_iter()
        .map(|m| (m.file_name.to_ascii_lowercase(), m.display_name))
        .collect();

    if mods_dir.is_dir() {
        if let Ok(rd) = fs::read_dir(mods_dir) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_file()
                    && p.extension()
                        .and_then(|s| s.to_str())
                        .map(|s| s.eq_ignore_ascii_case("jar"))
                        .unwrap_or(false)
                {
                    if let Ok(bytes) = fs::read(&p) {
                        let sha1 = hex::encode(Sha1::digest(&bytes));
                        let fname = p
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or("mod.jar")
                            .to_string();
                        let disp = meta_map
                            .get(&fname.to_ascii_lowercase())
                            .cloned()
                            .unwrap_or(fname);
                        hash_to_name.insert(sha1, disp);
                    }
                }
            }
        }
    }

    let total_jars = hash_to_name.len();
    let mut resolved: Vec<ShareModEntry> = Vec::new();
    let mut skipped_names: Vec<String> = Vec::new();

    if total_jars > 0 {
        let hashes: Vec<String> = hash_to_name.keys().cloned().collect();
        let client = build_http_client();
        let bases = if prefer_mcim {
            ["https://mod.mcimirror.top/modrinth/v2", "https://api.modrinth.com/v2"]
        } else {
            ["https://api.modrinth.com/v2", "https://mod.mcimirror.top/modrinth/v2"]
        };
        let payload = json!({ "hashes": hashes, "algorithm": "sha1" });
        let mut resp_map: Option<serde_json::Map<String, Value>> = None;
        for base in bases {
            let url = format!("{}/version_files", base);
            if let Ok(r) = client.post(&url).json(&payload).send().await {
                if r.status().is_success() {
                    if let Ok(v) = r.json::<Value>().await {
                        if let Some(m) = v.as_object() {
                            resp_map = Some(m.clone());
                            break;
                        }
                    }
                }
            }
        }
        let map = resp_map.ok_or_else(|| "无法连接 Modrinth 批量指纹识别接口，请稍后重试".to_string())?;
        let mut seen_pids: HashSet<String> = HashSet::new();
        for (h, disp) in &hash_to_name {
            if let Some(vo) = map.get(h) {
                let pid = vo.get("project_id").and_then(|s| s.as_str()).unwrap_or("").to_string();
                let vid = vo.get("id").and_then(|s| s.as_str()).unwrap_or("").to_string();
                if !pid.is_empty() && seen_pids.insert(pid.clone()) {
                    resolved.push(ShareModEntry {
                        pid,
                        vid,
                        name: disp.clone(),
                        kind: "mod".into(),
                    });
                }
            } else {
                skipped_names.push(disp.clone());
            }
        }
        resolved.sort_by(|a, b| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()));
    }

    let share_payload = InstanceSharePayload {
        v: 1,
        name: inst_id.to_string(),
        mc: mc_version.to_string(),
        loader: loader.to_string(),
        ram_mb,
        mods: resolved.clone(),
    };
    let code = encode_share_code(&share_payload)?;
    Ok(ShareExportResult {
        code,
        resolved_count: resolved.len(),
        total_jars,
        skipped_names,
    })
}

// ── Curated One-Click Starter Recipe Bundles ─────────────────────────────────

#[derive(Debug, Clone, Serialize)]
pub struct RecipeModItem {
    pub project_id: String,
    pub mod_id: String,
    pub name: String,
    pub desc: String,
    pub kind: String, // "mod" | "shader"
    pub installed: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct StarterRecipeBundle {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub badge: String,
    pub icon: String,
    pub supported: bool,
    pub unsupported_hint: String,
    pub items: Vec<RecipeModItem>,
}

pub fn list_starter_recipes(loader: &str, game_dir: &Path) -> Vec<StarterRecipeBundle> {
    let low = loader.to_ascii_lowercase();
    let is_fabric = low.contains("fabric") || low.contains("quilt");
    let is_forge = low.contains("forge") || low.contains("neoforge");

    let mut installed_keys: HashSet<String> = mods::scan_mods_dir(&game_dir.join("mods"))
        .into_iter()
        .filter(|m| !m.disabled)
        .flat_map(|m| {
            let mut v = vec![m.file_name.to_ascii_lowercase()];
            if !m.mod_id.is_empty() {
                v.push(m.mod_id.to_ascii_lowercase());
            }
            v
        })
        .collect();
    if let Ok(rd) = fs::read_dir(game_dir.join("shaderpacks")) {
        for e in rd.flatten() {
            if let Some(n) = e.file_name().to_str() {
                installed_keys.insert(n.to_ascii_lowercase());
            }
        }
    }

    let has = |needle: &str| installed_keys.iter().any(|k| k == needle || k.contains(needle));
    let mk = |pid: &str, mid: &str, name: &str, desc: &str, kind: &str| RecipeModItem {
        project_id: pid.into(),
        mod_id: mid.into(),
        name: name.into(),
        desc: desc.into(),
        kind: kind.into(),
        installed: has(mid),
    };

    let supported = is_fabric || is_forge;
    let hint = if supported {
        String::new()
    } else {
        "当前实例为原版 Vanilla，请先在「版本设置 → 安装」或「下载」页装上 Fabric / NeoForge / Forge 加载器。".into()
    };

    let esports_items = if is_forge {
        vec![
            mk("sk9rgfiA", "embeddium", "Embeddium", "Forge/NeoForge 帧率翻倍渲染核心", "mod"),
            mk("uXXizFIs", "ferritecore", "FerriteCore", "削减 30%~50% 方块状态内存占用", "mod"),
            mk("NNAgCjsB", "entityculling", "Entity Culling", "异步剔除视野外不可见实体", "mod"),
            mk("nmDcB62a", "modernfix", "ModernFix", "大幅缩短整合包启动时间与内存峰值", "mod"),
        ]
    } else {
        vec![
            mk("P7dR8mSH", "fabric-api", "Fabric API", "Fabric 生态核心必需前置库", "mod"),
            mk("AANobbMI", "sodium", "Sodium", "新一代 OpenGL 渲染引擎，帧率翻倍", "mod"),
            mk("gvQqBUqZ", "lithium", "Lithium", "逻辑/AI/物理全面无损提速", "mod"),
            mk("uXXizFIs", "ferritecore", "FerriteCore", "大幅削减内存占用，降低 GC 卡顿", "mod"),
            mk("NNAgCjsB", "entityculling", "Entity Culling", "异步剔除遮挡不可见实体", "mod"),
            mk("5ZwdcRci", "immediatelyfast", "ImmediatelyFast", "加速粒子/GUI/文字批量渲染", "mod"),
        ]
    };

    let cinematic_items = if is_forge {
        vec![
            mk("sk9rgfiA", "embeddium", "Embeddium", "高性能渲染引擎底座", "mod"),
            mk("GchcoXML", "oculus", "Oculus", "Forge 现代光影加载器", "mod"),
            mk("Q1vvjJYV", "bsl", "BSL Shaders", "高口碑电影级写实暖调光影包", "shader"),
            mk("HVnmMxH1", "complementary", "Complementary Reimagined", "保留方块美学的高帧率光影", "shader"),
        ]
    } else {
        vec![
            mk("P7dR8mSH", "fabric-api", "Fabric API", "Fabric 生态必需前置", "mod"),
            mk("AANobbMI", "sodium", "Sodium", "高帧率渲染引擎底座", "mod"),
            mk("YL57xq9U", "iris", "Iris Shaders", "与 Sodium 完美兼容的现代光影加载器", "mod"),
            mk("Q1vvjJYV", "bsl", "BSL Shaders", "高口碑电影级写实暖调光影包", "shader"),
            mk("HVnmMxH1", "complementary", "Complementary Reimagined", "保留方块美学的高帧率光影", "shader"),
        ]
    };

    let technical_items = if is_forge {
        vec![
            mk("u6dRKJwZ", "jei", "JEI 物品管理器", "查询全部合成配方与用途", "mod"),
            mk("nvQzSEkH", "jade", "Jade 方块信息", "准星指向实时显示方块/红石/容器状态", "mod"),
            mk("aC3cM3Vq", "mousetweaks", "Mouse Tweaks", "滚轮拖拽整理背包神器", "mod"),
            mk("EsAfCjCV", "appleskin", "AppleSkin", "显示食物饱和度与饥饿值恢复预览", "mod"),
        ]
    } else {
        vec![
            mk("P7dR8mSH", "fabric-api", "Fabric API", "Fabric 生态必需前置", "mod"),
            mk("GcWjdA9I", "malilib", "MaLiLib", "生电三件套共同前置库", "mod"),
            mk("bEpr0Arc", "litematica", "Litematica 投影", "红石机器蓝图投影与材料清单", "mod"),
            mk("TQTTVgYE", "minihud", "MiniHUD", "坐标/TPS/刷怪球/区块边界实时 HUD", "mod"),
            mk("t5wuYk45", "tweakeroo", "Tweakeroo", "灵魂出窍、精准放置与百项建筑辅助", "mod"),
            mk("TQTTVgYE", "carpet", "Carpet Mod", "生电必备假人/tick 调速与红石分析", "mod"),
        ]
    };
    // Fix Carpet Mod project_id (real Modrinth ID: tqQpq1VN -> carpet)
    let technical_items: Vec<RecipeModItem> = technical_items
        .into_iter()
        .map(|mut item| {
            if item.mod_id == "carpet" {
                item.project_id = "TQTTVgYE".into(); // overridden cleanly below
                item.project_id = "tqQpq1VN".into();
            }
            item
        })
        .collect();

    let qol_items = if is_forge {
        vec![
            mk("u6dRKJwZ", "jei", "JEI 物品管理器", "全物品合成表查询", "mod"),
            mk("nvQzSEkH", "jade", "Jade 信息提示", "指向显示方块与生物血量信息", "mod"),
            mk("1bokaNcj", "xaerominimap", "Xaero's Minimap", "清爽高颜值实时小地图与路径点", "mod"),
            mk("EsAfCjCV", "appleskin", "AppleSkin", "直观显示隐藏饱和度", "mod"),
            mk("aC3cM3Vq", "mousetweaks", "Mouse Tweaks", "滑鼠拖动快捷分堆与整理", "mod"),
        ]
    } else {
        vec![
            mk("P7dR8mSH", "fabric-api", "Fabric API", "Fabric 核心前置库", "mod"),
            mk("mOgUt4GM", "modmenu", "Mod Menu", "游戏内优雅管理已安装 Mod 列表", "mod"),
            mk("nvQzSEkH", "jade", "Jade 信息提示", "指向显示方块与生物血量信息", "mod"),
            mk("1bokaNcj", "xaerominimap", "Xaero's Minimap", "清爽高颜值实时小地图与路径点", "mod"),
            mk("EsAfCjCV", "appleskin", "AppleSkin", "直观显示隐藏饱和度", "mod"),
            mk("aC3cM3Vq", "mousetweaks", "Mouse Tweaks", "鼠标滚轮拖拽快捷整理背包", "mod"),
        ]
    };

    vec![
        StarterRecipeBundle {
            id: "esports".into(),
            title: "极致高帧电竞包".into(),
            subtitle: "帧率暴涨 200%~400%，零画质破坏，联机生存必备底座".into(),
            badge: "性能优化".into(),
            icon: "activity".into(),
            supported,
            unsupported_hint: hint.clone(),
            items: esports_items,
        },
        StarterRecipeBundle {
            id: "cinematic".into(),
            title: "电影级光影画质包".into(),
            subtitle: "渲染引擎 + 现代光影加载器 + 两套口碑光影一次配齐".into(),
            badge: "视觉画质".into(),
            icon: "sparkles".into(),
            supported,
            unsupported_hint: hint.clone(),
            items: cinematic_items,
        },
        StarterRecipeBundle {
            id: "technical".into(),
            title: "生电红石效率包".into(),
            subtitle: if is_forge {
                "JEI 合成查询、Jade 方块状态、饱和度与背包整理效率套件".into()
            } else {
                "Litematica 蓝图投影、MiniHUD、Tweakeroo 与 Carpet 一键配齐".into()
            },
            badge: "硬核生电".into(),
            icon: "cpu".into(),
            supported,
            unsupported_hint: hint.clone(),
            items: technical_items,
        },
        StarterRecipeBundle {
            id: "qol".into(),
            title: "原版增强 QoL 舒适包".into(),
            subtitle: "小地图、方块提示、饱和度与背包整理，原汁原味不破坏平衡".into(),
            badge: "休闲生存".into(),
            icon: "layers".into(),
            supported,
            unsupported_hint: hint,
            items: qol_items,
        },
    ]
}

pub fn parse_project_kind(s: &str) -> ProjectKind {
    match s.to_ascii_lowercase().as_str() {
        "shader" => ProjectKind::Shader,
        "resourcepack" => ProjectKind::ResourcePack,
        "datapack" => ProjectKind::Datapack,
        "modpack" => ProjectKind::Modpack,
        _ => ProjectKind::Mod,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn share_code_roundtrip_is_compact_and_lossless() {
        let p = InstanceSharePayload {
            v: 1,
            name: "1.21.4-Fabric-Coop".into(),
            mc: "1.21.4".into(),
            loader: "Fabric".into(),
            ram_mb: 4096,
            mods: vec![
                ShareModEntry { pid: "AANobbMI".into(), vid: "v123".into(), name: "Sodium".into(), kind: "mod".into() },
                ShareModEntry { pid: "gvQqBUqZ".into(), vid: "v456".into(), name: "Lithium".into(), kind: "mod".into() },
            ],
        };
        let code = encode_share_code(&p).unwrap();
        assert!(code.starts_with("TSURU-MODS-"));
        assert!(code.len() < 260, "share code should stay compact, got {} chars", code.len());
        let dec = decode_share_code(&code).unwrap();
        assert_eq!(dec.name, "1.21.4-Fabric-Coop");
        assert_eq!(dec.mc, "1.21.4");
        assert_eq!(dec.mods.len(), 2);
        assert_eq!(dec.mods[0].vid, "v123");
    }

    #[test]
    fn share_code_rejects_bad_prefix_or_corrupt_bytes() {
        assert!(!preview_share_code("HELLO-WORLD").valid);
        assert!(!preview_share_code("TSURU-MODS-!!!notbase64!!!").valid);
    }

    #[test]
    fn starter_recipes_adapt_to_loader() {
        let tmp = std::env::temp_dir();
        let fab = list_starter_recipes("Fabric", &tmp);
        assert_eq!(fab.len(), 4);
        assert!(fab[0].supported);
        assert!(fab[0].items.iter().any(|i| i.mod_id == "sodium"));

        let fge = list_starter_recipes("Forge", &tmp);
        assert!(fge[0].items.iter().any(|i| i.mod_id == "embeddium"));

        let van = list_starter_recipes("Vanilla", &tmp);
        assert!(!van[0].supported);
    }
}
