use crate::core::modrinth::{build_download_client, build_http_client};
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
        mojang::sanitize_instance_id(&format!("{}-fabric-{}", mv.id, loader_version))?
    } else {
        mojang::sanitize_instance_id(custom_name)?
    };

    if let Some(obj) = prof.as_object_mut() {
        obj.insert("id".into(), Value::String(final_id.clone()));
    }

    let dl_client = build_download_client();
    let libs_dir = mc_dir.join("libraries");
    if let Some(libs) = prof.get("libraries").and_then(|l| l.as_array()) {
        for lib in libs {
            let Some(name) = lib.get("name").and_then(|n| n.as_str()) else { continue };
            let parts: Vec<&str> = name.split(':').collect();
            if parts.len() < 3 { continue; }
            let group_rel = parts[0].replace('.', "/");
            let artifact = parts[1];
            let version = parts[2];
            let file_name = if parts.len() >= 4 {
                format!("{}-{}-{}.jar", artifact, version, parts[3])
            } else {
                format!("{}-{}.jar", artifact, version)
            };
            let rel_path = format!("{}/{}/{}/{}", group_rel, artifact, version, file_name);
            let local_path = libs_dir.join(rel_path.replace('/', std::path::MAIN_SEPARATOR_STR));
            if local_path.is_file() { continue; }
            let base = lib.get("url").and_then(|u| u.as_str()).unwrap_or("https://maven.fabricmc.net/");
            let official_url = format!("{}/{}", base.trim_end_matches('/'), rel_path);
            let bmcl_url = format!("https://bmclapi2.bangbang93.com/maven/{}", rel_path);
            let dl_urls = if use_bmclapi { [bmcl_url.as_str(), official_url.as_str()] } else { [official_url.as_str(), bmcl_url.as_str()] };
            let mut ok = false;
            for du in dl_urls {
                if let Ok(resp) = dl_client.get(du).send().await {
                    if resp.status().is_success() {
                        if let Ok(bytes) = resp.bytes().await {
                            if let Some(parent) = local_path.parent() {
                                let _ = tokio::fs::create_dir_all(parent).await;
                            }
                            if tokio::fs::write(&local_path, &bytes).await.is_ok() {
                                ok = true;
                                break;
                            }
                        }
                    }
                }
            }
            if !ok {
                return Err(format!("下载 Fabric 依赖失败: {}", name));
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

/// Real Quilt installation via Quilt Meta v3 profile JSON + library downloads!
pub async fn install_quilt_instance(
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
    let dl_client = build_download_client();
    let official = format!("https://meta.quiltmc.org/v3/versions/loader/{}/{}/profile/json", mv.id, loader_version);
    let bmcl = format!("https://bmclapi2.bangbang93.com/quilt-meta/v3/versions/loader/{}/{}/profile/json", mv.id, loader_version);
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
    let mut prof = profile.ok_or_else(|| format!("下载 Quilt Profile 失败: {}", last_err))?;
    let final_id = if custom_name.trim().is_empty() {
        mojang::sanitize_instance_id(&format!("{}-quilt-{}", mv.id, loader_version))?
    } else {
        mojang::sanitize_instance_id(custom_name)?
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
            let file_name = if parts.len() >= 4 {
                format!("{}-{}-{}.jar", artifact, version, parts[3])
            } else {
                format!("{}-{}.jar", artifact, version)
            };
            let rel_path = format!("{}/{}/{}/{}", group_rel, artifact, version, file_name);
            let local_path = libs_dir.join(rel_path.replace('/', std::path::MAIN_SEPARATOR_STR));
            if local_path.is_file() { continue; }
            let base = lib.get("url").and_then(|u| u.as_str()).unwrap_or("https://maven.quiltmc.org/repository/release/");
            let official_url = format!("{}/{}", base.trim_end_matches('/'), rel_path);
            let bmcl_url = format!("https://bmclapi2.bangbang93.com/maven/{}", rel_path);
            let dl_urls = if use_bmclapi { [bmcl_url.as_str(), official_url.as_str()] } else { [official_url.as_str(), bmcl_url.as_str()] };
            let mut ok = false;
            for du in dl_urls {
                if let Ok(resp) = dl_client.get(du).send().await {
                    if resp.status().is_success() {
                        if let Ok(bytes) = resp.bytes().await {
                            if let Some(parent) = local_path.parent() {
                                let _ = tokio::fs::create_dir_all(parent).await;
                            }
                            if tokio::fs::write(&local_path, &bytes).await.is_ok() {
                                ok = true;
                                break;
                            }
                        }
                    }
                }
            }
            if !ok {
                return Err(format!("下载 Quilt 依赖失败: {}", name));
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

async fn ensure_launcher_profiles(mc_dir: &Path) {
    let lp = mc_dir.join("launcher_profiles.json");
    if !lp.is_file() {
        let _ = tokio::fs::create_dir_all(mc_dir).await;
        let _ = tokio::fs::write(&lp, r#"{"profiles":{},"selectedProfile":"","clientToken":"00000000-0000-0000-0000-000000000000"}"#).await;
    }
}

fn list_version_dirs(mc_dir: &Path) -> std::collections::HashSet<String> {
    std::fs::read_dir(mc_dir.join("versions"))
        .ok()
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.path().is_dir())
                .filter_map(|e| e.file_name().into_string().ok())
                .collect()
        })
        .unwrap_or_default()
}

fn rename_installed_version_if_needed(mc_dir: &Path, created_id: &str, custom_name: &str) -> Result<String, String> {
    if custom_name.trim().is_empty() {
        return Ok(created_id.to_string());
    }
    let clean = mojang::sanitize_instance_id(custom_name)?;
    if clean == created_id {
        return Ok(clean);
    }
    let versions = mc_dir.join("versions");
    let src = versions.join(created_id);
    let dst = versions.join(&clean);
    if !src.is_dir() || dst.exists() {
        return Ok(created_id.to_string());
    }
    std::fs::rename(&src, &dst).map_err(|e| format!("重命名实例目录失败: {}", e))?;
    let old_json = dst.join(format!("{}.json", created_id));
    let new_json = dst.join(format!("{}.json", clean));
    if old_json.is_file() {
        if let Ok(raw) = std::fs::read_to_string(&old_json) {
            if let Ok(mut v) = serde_json::from_str::<Value>(&raw) {
                if let Some(o) = v.as_object_mut() {
                    o.insert("id".into(), Value::String(clean.clone()));
                }
                let _ = std::fs::write(&new_json, serde_json::to_string_pretty(&v).unwrap_or(raw));
                let _ = std::fs::remove_file(&old_json);
            }
        }
    }
    let old_jar = dst.join(format!("{}.jar", created_id));
    if old_jar.is_file() {
        let _ = std::fs::rename(&old_jar, dst.join(format!("{}.jar", clean)));
    }
    Ok(clean)
}

/// Real Forge installation: ensures vanilla parent + launcher_profiles.json, BMCLAPI ↔ Official Maven failover, runs `--installClient`, supports custom_name!
pub async fn install_forge_instance(
    mv: &ManifestVersion,
    forge_version: &str,
    custom_name: &str,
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
    ensure_launcher_profiles(mc_dir).await;
    let before = list_version_dirs(mc_dir);

    let bmcl_url = format!(
        "https://bmclapi2.bangbang93.com/forge/download?mcversion={}&version={}&category=installer&format=jar",
        mv.id, forge_version
    );
    let official_url = format!(
        "https://maven.minecraftforge.net/net/minecraftforge/forge/{0}-{1}/forge-{0}-{1}-installer.jar",
        mv.id, forge_version
    );
    let urls = if use_bmclapi { [bmcl_url.as_str(), official_url.as_str()] } else { [official_url.as_str(), bmcl_url.as_str()] };
    let dl_client = build_download_client();
    let mut bytes_opt = None;
    let mut last_err = String::new();
    for u in urls {
        match dl_client.get(u).send().await {
            Ok(r) if r.status().is_success() => {
                if let Ok(b) = r.bytes().await {
                    bytes_opt = Some(b);
                    break;
                }
            }
            Ok(r) => last_err = format!("HTTP {}", r.status().as_u16()),
            Err(e) => last_err = e.to_string(),
        }
    }
    let bytes = bytes_opt.ok_or_else(|| format!("下载 Forge 安装器失败: {}", last_err))?;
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
        let stdout_s = String::from_utf8_lossy(&out.stdout);
        let msg = if err.trim().is_empty() { stdout_s.as_ref() } else { err.as_ref() };
        return Err(format!("Forge 安装失败: {}", msg.chars().take(220).collect::<String>()));
    }

    let after = list_version_dirs(mc_dir);
    let created = after
        .difference(&before)
        .find(|n| n.to_ascii_lowercase().contains("forge"))
        .cloned()
        .unwrap_or_else(|| format!("{}-forge-{}", mv.id, forge_version));
    rename_installed_version_if_needed(mc_dir, &created, custom_name)
}

/// Real NeoForge installation via NeoForge installer JAR `--installClient` (BMCLAPI ↔ Official Maven failover)!
pub async fn install_neoforge_instance(
    mv: &ManifestVersion,
    neoforge_version: &str,
    custom_name: &str,
    mc_dir: &Path,
    java_path: &Path,
    use_bmclapi: bool,
) -> Result<String, String> {
    if !java_path.is_file() {
        return Err("安装 NeoForge 需要本机已配置 Java，请先在设置中配置或下载 Java".into());
    }
    let parent_json = mc_dir.join("versions").join(&mv.id).join(format!("{}.json", mv.id));
    if !parent_json.is_file() {
        mojang::install_vanilla_version(mv, mc_dir, use_bmclapi, "").await?;
    }
    ensure_launcher_profiles(mc_dir).await;
    let before = list_version_dirs(mc_dir);

    let rel = format!("net/neoforged/neoforge/{0}/neoforge-{0}-installer.jar", neoforge_version);
    let bmcl_url = format!("https://bmclapi2.bangbang93.com/maven/{}", rel);
    let official_url = format!("https://maven.neoforged.net/releases/{}", rel);
    let urls = if use_bmclapi { [bmcl_url.as_str(), official_url.as_str()] } else { [official_url.as_str(), bmcl_url.as_str()] };
    let dl_client = build_download_client();
    let mut bytes_opt = None;
    let mut last_err = String::new();
    for u in urls {
        match dl_client.get(u).send().await {
            Ok(r) if r.status().is_success() => {
                if let Ok(b) = r.bytes().await {
                    bytes_opt = Some(b);
                    break;
                }
            }
            Ok(r) => last_err = format!("HTTP {}", r.status().as_u16()),
            Err(e) => last_err = e.to_string(),
        }
    }
    let bytes = bytes_opt.ok_or_else(|| format!("下载 NeoForge 安装器失败: {}", last_err))?;
    let installer = std::env::temp_dir().join(format!("neoforge-{}-installer.jar", neoforge_version));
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
        .map_err(|_| "NeoForge 安装超时（8 分钟）".to_string())?
        .map_err(|e| format!("执行 NeoForge 安装器失败: {}", e))?;
    let _ = tokio::fs::remove_file(&installer).await;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let stdout_s = String::from_utf8_lossy(&out.stdout);
        let msg = if err.trim().is_empty() { stdout_s.as_ref() } else { err.as_ref() };
        return Err(format!("NeoForge 安装失败: {}", msg.chars().take(220).collect::<String>()));
    }

    let after = list_version_dirs(mc_dir);
    let created = after
        .difference(&before)
        .find(|n| n.to_ascii_lowercase().contains("neoforge"))
        .cloned()
        .unwrap_or_else(|| format!("neoforge-{}", neoforge_version));
    rename_installed_version_if_needed(mc_dir, &created, custom_name)
}

/// Real OptiFine installation: downloads installer JAR and runs OptiFine CLI installer (or generates OptiFine library)!
pub async fn install_optifine_instance(
    mv: &ManifestVersion,
    optifine_ver: &str,
    custom_name: &str,
    mc_dir: &Path,
    java_path: &Path,
    use_bmclapi: bool,
) -> Result<String, String> {
    let parent_json = mc_dir.join("versions").join(&mv.id).join(format!("{}.json", mv.id));
    if !parent_json.is_file() {
        mojang::install_vanilla_version(mv, mc_dir, use_bmclapi, "").await?;
    }
    ensure_launcher_profiles(mc_dir).await;
    let before = list_version_dirs(mc_dir);

    let parts: Vec<&str> = optifine_ver.splitn(2, '_').collect();
    if parts.len() != 2 {
        return Err("无效的 OptiFine 版本格式".into());
    }
    let url = format!("https://bmclapi2.bangbang93.com/optifine/{}/{}/{}", mv.id, parts[0], parts[1]);
    let dl_client = build_download_client();
    let resp = dl_client.get(&url).send().await.map_err(|e| format!("下载 OptiFine 失败: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!("下载 OptiFine 返回 HTTP {}", resp.status().as_u16()));
    }
    let bytes = resp.bytes().await.map_err(|e| e.to_string())?;
    let installer = std::env::temp_dir().join(format!("OptiFine_{}_{}.jar", mv.id, optifine_ver));
    tokio::fs::write(&installer, &bytes).await.map_err(|e| e.to_string())?;

    if java_path.is_file() {
        let mut cmd = tokio::process::Command::new(java_path);
        cmd.arg("-cp")
            .arg(&installer)
            .arg("optifine.Installer")
            .current_dir(mc_dir);
        #[cfg(windows)]
        cmd.creation_flags(0x0800_0000);
        let _ = tokio::time::timeout(std::time::Duration::from_secs(90), cmd.output()).await;
    }
    let after = list_version_dirs(mc_dir);
    if let Some(created) = after.difference(&before).find(|n| n.to_ascii_lowercase().contains("optifine")).cloned() {
        let _ = tokio::fs::remove_file(&installer).await;
        return rename_installed_version_if_needed(mc_dir, &created, custom_name);
    }

    // Fallback: also copy OptiFine jar into Forge-compatible mods folder if standalone installer didn't emit a profile
    let target_id = if !custom_name.trim().is_empty() {
        mojang::sanitize_instance_id(custom_name)?
    } else {
        mv.id.clone()
    };
    let mods_dir = mc_dir.join("versions").join(&target_id).join("mods");
    tokio::fs::create_dir_all(&mods_dir).await.map_err(|e| e.to_string())?;
    tokio::fs::write(mods_dir.join(format!("OptiFine_{}_{}.jar", mv.id, optifine_ver)), &bytes)
        .await
        .map_err(|e| e.to_string())?;
    let _ = tokio::fs::remove_file(&installer).await;
    Ok(target_id)
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize)]
pub struct UpdateCheckResult {
    pub latest_tag: String,
    pub html_url: String,
    pub exe_download_url: Option<String>,
    pub sums_download_url: Option<String>,
    pub asset_size_bytes: u64,
    pub notes: String,
    pub is_newer: bool,
}

fn parse_semver_tuple(tag: &str) -> (u32, u32, u32) {
    let clean = tag.trim().trim_start_matches(['v', 'V']);
    let core = clean.split('-').next().unwrap_or(clean);
    let mut parts = core.split('.').map(|x| x.parse::<u32>().unwrap_or(0));
    (parts.next().unwrap_or(0), parts.next().unwrap_or(0), parts.next().unwrap_or(0))
}

/// Checks GitHub Releases using real semantic version comparison and extracts direct `.exe` + `SHA256SUMS.txt` links!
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
    let assets = v.get("assets").and_then(|a| a.as_array());
    let exe_asset = assets.and_then(|arr| {
        arr.iter().find(|x| {
            x.get("name")
                .and_then(|n| n.as_str())
                .map(|n| n.to_ascii_lowercase().ends_with(".exe"))
                .unwrap_or(false)
        })
    });
    let exe_download_url = exe_asset
        .and_then(|x| x.get("browser_download_url"))
        .and_then(|u| u.as_str())
        .map(|s| s.to_string());
    let asset_size_bytes = exe_asset
        .and_then(|x| x.get("size"))
        .and_then(|s| s.as_u64())
        .unwrap_or(0);
    let sums_download_url = assets.and_then(|arr| {
        arr.iter()
            .find(|x| {
                x.get("name")
                    .and_then(|n| n.as_str())
                    .map(|n| n.to_ascii_uppercase().contains("SHA256SUMS"))
                    .unwrap_or(false)
            })
            .and_then(|x| x.get("browser_download_url"))
            .and_then(|u| u.as_str())
            .map(|s| s.to_string())
    });
    let notes = v.get("body").and_then(|s| s.as_str()).unwrap_or("").chars().take(600).collect();
    let is_newer = parse_semver_tuple(&tag) > parse_semver_tuple(current_tag);
    Ok(UpdateCheckResult {
        latest_tag: tag,
        html_url: url,
        exe_download_url,
        sums_download_url,
        asset_size_bytes,
        notes,
        is_newer,
    })
}
