use crate::core::modrinth::build_http_client;
use crate::core::mojang::{self, ManifestVersion};
use serde_json::Value;
use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LoaderKind {
    Vanilla,
    Fabric,
    Forge,
    NeoForge,
    Quilt,
    OptiFine,
}

impl LoaderKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Vanilla => "原版 (Vanilla)",
            Self::Fabric => "Fabric",
            Self::Forge => "Forge",
            Self::NeoForge => "NeoForge",
            Self::Quilt => "Quilt",
            Self::OptiFine => "OptiFine",
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize)]
pub struct LoaderVersionItem {
    pub version: String,
    pub stable: bool,
    pub extra: String,
}

pub async fn fetch_fabric_versions(mc_version: &str, use_bmclapi: bool) -> Result<Vec<LoaderVersionItem>, String> {
    let client = build_http_client();
    let bmcl = format!("https://bmclapi2.bangbang93.com/fabric-meta/v2/versions/loader/{}", mc_version);
    let official = format!("https://meta.fabricmc.net/v2/versions/loader/{}", mc_version);
    let urls = if use_bmclapi { [bmcl.as_str(), official.as_str()] } else { [official.as_str(), bmcl.as_str()] };

    let mut last_err = String::new();
    for url in urls {
        match client.get(url).send().await {
            Ok(r) if r.status().is_success() => {
                if let Ok(arr) = r.json::<Vec<Value>>().await {
                    let items: Vec<LoaderVersionItem> = arr
                        .into_iter()
                        .filter_map(|v| {
                            let loader = v.get("loader")?;
                            let ver = loader.get("version")?.as_str()?.to_string();
                            let stable = loader.get("stable").and_then(|b| b.as_bool()).unwrap_or(true);
                            Some(LoaderVersionItem {
                                version: ver,
                                stable,
                                extra: if stable { "稳定版".into() } else { "测试版".into() },
                            })
                        })
                        .take(30)
                        .collect();
                    return Ok(items);
                }
            }
            Ok(r) => last_err = format!("HTTP {}", r.status().as_u16()),
            Err(e) => last_err = e.to_string(),
        }
    }
    Err(format!("获取 Fabric 版本失败: {}", last_err))
}

pub async fn fetch_forge_versions(mc_version: &str) -> Result<Vec<LoaderVersionItem>, String> {
    let client = build_http_client();
    let url = format!("https://bmclapi2.bangbang93.com/forge/minecraft/{}", mc_version);
    let resp = client.get(&url).send().await.map_err(|e| format!("获取 Forge 失败: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!("Forge 接口返回 HTTP {}", resp.status().as_u16()));
    }
    let arr: Vec<Value> = resp.json().await.map_err(|e| e.to_string())?;
    let mut items: Vec<LoaderVersionItem> = arr
        .into_iter()
        .filter_map(|v| {
            let ver = v.get("version")?.as_str()?.to_string();
            let build = v.get("build").and_then(|b| b.as_u64()).unwrap_or(0);
            Some(LoaderVersionItem {
                version: ver,
                stable: true,
                extra: format!("Build #{}", build),
            })
        })
        .collect();
    items.reverse();
    items.truncate(30);
    Ok(items)
}

pub async fn fetch_neoforge_versions(mc_version: &str) -> Result<Vec<LoaderVersionItem>, String> {
    let client = build_http_client();
    let url = format!("https://bmclapi2.bangbang93.com/neoforge/list/{}", mc_version);
    let resp = client.get(&url).send().await.map_err(|e| format!("获取 NeoForge 失败: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!("NeoForge 暂不支持 MC {} (HTTP {})", mc_version, resp.status().as_u16()));
    }
    let arr: Vec<Value> = resp.json().await.map_err(|e| e.to_string())?;
    let mut items: Vec<LoaderVersionItem> = arr
        .into_iter()
        .filter_map(|v| {
            let ver = v.get("version")?.as_str()?.to_string();
            Some(LoaderVersionItem {
                version: ver,
                stable: true,
                extra: "NeoForge".into(),
            })
        })
        .collect();
    items.reverse();
    items.truncate(24);
    Ok(items)
}

pub async fn fetch_quilt_versions(mc_version: &str) -> Result<Vec<LoaderVersionItem>, String> {
    let client = build_http_client();
    let url = format!("https://meta.quiltmc.org/v3/versions/loader/{}", mc_version);
    let resp = client.get(&url).send().await.map_err(|e| format!("获取 Quilt 失败: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!("Quilt 暂不支持 MC {}", mc_version));
    }
    let arr: Vec<Value> = resp.json().await.map_err(|e| e.to_string())?;
    Ok(arr
        .into_iter()
        .filter_map(|v| {
            let ver = v.get("loader")?.get("version")?.as_str()?.to_string();
            Some(LoaderVersionItem {
                version: ver,
                stable: true,
                extra: "Quilt".into(),
            })
        })
        .take(20)
        .collect())
}

pub async fn fetch_optifine_versions(mc_version: &str) -> Result<Vec<LoaderVersionItem>, String> {
    let client = build_http_client();
    let url = format!("https://bmclapi2.bangbang93.com/optifine/{}", mc_version);
    let resp = client.get(&url).send().await.map_err(|e| format!("获取 OptiFine 失败: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!("OptiFine 接口返回 HTTP {}", resp.status().as_u16()));
    }
    let arr: Vec<Value> = resp.json().await.map_err(|e| e.to_string())?;
    let mut items: Vec<LoaderVersionItem> = arr
        .into_iter()
        .filter_map(|v| {
            let typ = v.get("type")?.as_str()?;
            let patch = v.get("patch")?.as_str()?;
            Some(LoaderVersionItem {
                version: format!("{}_{}", typ, patch),
                stable: !patch.contains("pre"),
                extra: v.get("filename").and_then(|f| f.as_str()).unwrap_or("").to_string(),
            })
        })
        .collect();
    items.reverse();
    items.truncate(24);
    Ok(items)
}

/// Installs a complete Fabric instance (parent vanilla + Fabric profile JSON + all Fabric libraries).
pub async fn install_fabric_instance(
    mv: &ManifestVersion,
    loader_version: &str,
    custom_name: &str,
    mc_dir: &Path,
    use_bmclapi: bool,
) -> Result<String, String> {
    let parent_json = mc_dir.join("versions").join(&mv.id).join(format!("{}.json", mv.id));
    if !parent_json.is_file() {
        mojang::install_vanilla_version(mv, mc_dir, use_bmclapi, "").await?;
    }

    let client = build_http_client();
    let bmcl = format!(
        "https://bmclapi2.bangbang93.com/fabric-meta/v2/versions/loader/{}/{}/profile/json",
        mv.id, loader_version
    );
    let official = format!(
        "https://meta.fabricmc.net/v2/versions/loader/{}/{}/profile/json",
        mv.id, loader_version
    );
    let urls = if use_bmclapi { [bmcl.as_str(), official.as_str()] } else { [official.as_str(), bmcl.as_str()] };

    let mut profile: Option<Value> = None;
    let mut last_err = String::new();
    for u in urls {
        match client.get(u).send().await {
            Ok(r) if r.status().is_success() => {
                if let Ok(v) = r.json::<Value>().await {
                    profile = Some(v);
                    break;
                }
            }
            Ok(r) => last_err = format!("HTTP {}", r.status().as_u16()),
            Err(e) => last_err = e.to_string(),
        }
    }
    let mut prof = profile.ok_or_else(|| format!("下载 Fabric Profile 失败: {}", last_err))?;

    let final_id = if custom_name.trim().is_empty() {
        format!("{}-fabric-{}", mv.id, loader_version)
    } else {
        custom_name.trim().to_string()
    };

    if let Some(obj) = prof.as_object_mut() {
        obj.insert("id".into(), Value::String(final_id.clone()));
    }

    let libs_dir = mc_dir.join("libraries");
    if let Some(libs) = prof.get("libraries").and_then(|l| l.as_array()) {
        for lib in libs {
            let Some(name) = lib.get("name").and_then(|n| n.as_str()) else { continue };
            let parts: Vec<&str> = name.split(':').collect();
            if parts.len() < 3 { continue; }
            let group_rel = parts[0].replace('.', "/");
            let artifact = parts[1];
            let version = parts[2];
            let rel_path = format!("{}/{}/{}/{}-{}.jar", group_rel, artifact, version, artifact, version);
            let local_path = libs_dir.join(rel_path.replace('/', std::path::MAIN_SEPARATOR_STR));
            if local_path.is_file() { continue; }
            let base = lib.get("url").and_then(|u| u.as_str()).unwrap_or("https://maven.fabricmc.net/");
            let official_url = format!("{}/{}", base.trim_end_matches('/'), rel_path);
            let bmcl_url = format!("https://bmclapi2.bangbang93.com/maven/{}", rel_path);
            let dl_urls = if use_bmclapi { [bmcl_url.as_str(), official_url.as_str()] } else { [official_url.as_str(), bmcl_url.as_str()] };
            for du in dl_urls {
                if let Ok(resp) = client.get(du).send().await {
                    if resp.status().is_success() {
                        if let Ok(bytes) = resp.bytes().await {
                            if let Some(parent) = local_path.parent() {
                                let _ = tokio::fs::create_dir_all(parent).await;
                            }
                            let _ = tokio::fs::write(&local_path, &bytes).await;
                            break;
                        }
                    }
                }
            }
        }
    }

    let ver_dir = mc_dir.join("versions").join(&final_id);
    tokio::fs::create_dir_all(&ver_dir).await.map_err(|e| e.to_string())?;
    let json_text = serde_json::to_string_pretty(&prof).map_err(|e| e.to_string())?;
    tokio::fs::write(ver_dir.join(format!("{}.json", final_id)), json_text)
        .await
        .map_err(|e| e.to_string())?;

    Ok(final_id)
}

/// Real Forge installation: ensures vanilla parent, downloads Forge installer JAR from BMCLAPI, and invokes Java `--installClient` silently!
pub async fn install_forge_instance(
    mv: &ManifestVersion,
    forge_version: &str,
    mc_dir: &Path,
    java_path: &Path,
    use_bmclapi: bool,
) -> Result<String, String> {
    if !java_path.is_file() {
        return Err("安装 Forge 需要本机已配置 Java，请先在设置中配置或下载 Java".into());
    }
    let parent_json = mc_dir.join("versions").join(&mv.id).join(format!("{}.json", mv.id));
    if !parent_json.is_file() {
        mojang::install_vanilla_version(mv, mc_dir, use_bmclapi, "").await?;
    }
    let url = format!(
        "https://bmclapi2.bangbang93.com/forge/download?mcversion={}&version={}&category=installer&format=jar",
        mv.id, forge_version
    );
    let client = reqwest::Client::builder()
        .user_agent("TsuruLauncher-Rust/1.2.0")
        .timeout(std::time::Duration::from_secs(180))
        .build()
        .unwrap_or_else(|_| build_http_client());
    let resp = client.get(&url).send().await.map_err(|e| format!("下载 Forge 安装器失败: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!("下载 Forge 安装器返回 HTTP {}", resp.status().as_u16()));
    }
    let bytes = resp.bytes().await.map_err(|e| e.to_string())?;
    let installer = std::env::temp_dir().join(format!("forge-{}-{}-installer.jar", mv.id, forge_version));
    tokio::fs::write(&installer, &bytes).await.map_err(|e| e.to_string())?;

    let mut cmd = tokio::process::Command::new(java_path);
    cmd.arg("-jar")
        .arg(&installer)
        .arg("--installClient")
        .arg(mc_dir);
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000);

    let out = tokio::time::timeout(std::time::Duration::from_secs(480), cmd.output())
        .await
        .map_err(|_| "Forge 安装超时（8 分钟）".to_string())?
        .map_err(|e| format!("执行 Forge 安装器失败: {}", e))?;
    let _ = tokio::fs::remove_file(&installer).await;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!("Forge 安装失败: {}", err.chars().take(180).collect::<String>()));
    }
    Ok(format!("{}-forge-{}", mv.id, forge_version))
}

/// Real OptiFine download: ensures vanilla parent and downloads OptiFine JAR into the version's `mods/` folder!
pub async fn install_optifine_instance(
    mv: &ManifestVersion,
    optifine_ver: &str,
    mc_dir: &Path,
    use_bmclapi: bool,
) -> Result<String, String> {
    let parent_json = mc_dir.join("versions").join(&mv.id).join(format!("{}.json", mv.id));
    if !parent_json.is_file() {
        mojang::install_vanilla_version(mv, mc_dir, use_bmclapi, "").await?;
    }
    let parts: Vec<&str> = optifine_ver.splitn(2, '_').collect();
    if parts.len() != 2 {
        return Err("无效的 OptiFine 版本格式".into());
    }
    let url = format!("https://bmclapi2.bangbang93.com/optifine/{}/{}/{}", mv.id, parts[0], parts[1]);
    let client = build_http_client();
    let resp = client.get(&url).send().await.map_err(|e| format!("下载 OptiFine 失败: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!("下载 OptiFine 返回 HTTP {}", resp.status().as_u16()));
    }
    let bytes = resp.bytes().await.map_err(|e| e.to_string())?;
    let mods_dir = mc_dir.join("versions").join(&mv.id).join("mods");
    tokio::fs::create_dir_all(&mods_dir).await.map_err(|e| e.to_string())?;
    tokio::fs::write(mods_dir.join(format!("OptiFine_{}_{}.jar", mv.id, optifine_ver)), &bytes)
        .await
        .map_err(|e| e.to_string())?;
    Ok(mv.id.clone())
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize)]
pub struct UpdateCheckResult {
    pub latest_tag: String,
    pub html_url: String,
    pub exe_download_url: Option<String>,
    pub notes: String,
    pub is_newer: bool,
}

fn parse_semver_tuple(tag: &str) -> (u32, u32, u32) {
    let clean = tag.trim().trim_start_matches(['v', 'V']);
    let core = clean.split('-').next().unwrap_or(clean);
    let mut parts = core.split('.').map(|x| x.parse::<u32>().unwrap_or(0));
    (parts.next().unwrap_or(0), parts.next().unwrap_or(0), parts.next().unwrap_or(0))
}

/// Checks GitHub Releases using real semantic version comparison and extracts direct `.exe` asset link!
pub async fn check_github_update(current_tag: &str) -> Result<UpdateCheckResult, String> {
    let client = build_http_client();
    let resp = client
        .get("https://api.github.com/repos/linyizhiyao/TsuruLauncher-Rust/releases/latest")
        .send()
        .await
        .map_err(|e| format!("连接 GitHub 更新接口失败: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!("GitHub 返回 HTTP {}", resp.status().as_u16()));
    }
    let v: Value = resp.json().await.map_err(|e| e.to_string())?;
    let tag = v.get("tag_name").and_then(|s| s.as_str()).unwrap_or("v1.2.0").to_string();
    let url = v
        .get("html_url")
        .and_then(|s| s.as_str())
        .unwrap_or("https://github.com/linyizhiyao/TsuruLauncher-Rust/releases")
        .to_string();
    let exe_download_url = v
        .get("assets")
        .and_then(|a| a.as_array())
        .and_then(|arr| {
            arr.iter()
                .find(|x| {
                    x.get("name")
                        .and_then(|n| n.as_str())
                        .map(|n| n.to_ascii_lowercase().ends_with(".exe"))
                        .unwrap_or(false)
                })
                .and_then(|x| x.get("browser_download_url"))
                .and_then(|u| u.as_str())
                .map(|s| s.to_string())
        });
    let notes = v.get("body").and_then(|s| s.as_str()).unwrap_or("").chars().take(360).collect();
    let is_newer = parse_semver_tuple(&tag) > parse_semver_tuple(current_tag);
    Ok(UpdateCheckResult {
        latest_tag: tag,
        html_url: url,
        exe_download_url,
        notes,
        is_newer,
    })
}
