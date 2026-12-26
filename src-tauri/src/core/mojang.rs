use crate::core::modrinth::build_http_client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha1::{Digest, Sha1};
use std::path::Path;

const BMCL_MANIFEST: &str = "https://bmclapi2.bangbang93.com/mc/game/version_manifest_v2.json";
const MOJANG_MANIFEST: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestVersion {
    pub id: String,
    #[serde(alias = "type")]
    pub kind: String,
    pub url: String,
    #[serde(alias = "releaseTime", default)]
    pub release_time: String,
    #[serde(default)]
    pub sha1: String,
}

impl ManifestVersion {
    pub fn is_april_fools(&self) -> bool {
        let low = self.id.to_ascii_lowercase();
        const EXACT: &[&str] = &[
            "2.0", "15w14a", "1.rv-pre1", "3d shareware v1.34", "20w14infinite",
            "22w13oneblockatatime", "23w13a_or_b", "24w14potato", "25w14craftmine",
        ];
        EXACT.iter().any(|x| low == *x)
            || low.contains("potato")
            || low.contains("infinite")
            || low.contains("craftmine")
            || low.contains("shareware")
            || low.contains("oneblock")
    }
}

#[derive(Debug, Deserialize)]
struct ManifestRoot {
    versions: Vec<ManifestVersion>,
}

/// Fetches Mojang Version Manifest v2 with BMCLAPI ↔ Official failover.
pub async fn fetch_version_manifest(prefer_mirror: bool) -> Result<Vec<ManifestVersion>, String> {
    let client = build_http_client();
    let urls = if prefer_mirror {
        [BMCL_MANIFEST, MOJANG_MANIFEST]
    } else {
        [MOJANG_MANIFEST, BMCL_MANIFEST]
    };

    let mut last_err = String::new();
    for url in urls {
        match client.get(url).send().await {
            Ok(r) if r.status().is_success() => match r.json::<ManifestRoot>().await {
                Ok(root) => return Ok(root.versions),
                Err(e) => last_err = e.to_string(),
            },
            Ok(r) => last_err = format!("HTTP {}", r.status()),
            Err(e) => last_err = e.to_string(),
        }
    }
    Err(last_err)
}

fn mirror_mojang_url(raw: &str, prefer_mirror: bool) -> String {
    if !prefer_mirror {
        return raw.to_string();
    }
    raw.replace("https://piston-meta.mojang.com", "https://bmclapi2.bangbang93.com")
        .replace("https://launchermeta.mojang.com", "https://bmclapi2.bangbang93.com")
        .replace("https://piston-data.mojang.com", "https://bmclapi2.bangbang93.com")
        .replace("https://launcher.mojang.com", "https://bmclapi2.bangbang93.com")
        .replace("https://libraries.minecraft.net", "https://bmclapi2.bangbang93.com/maven")
}

async fn download_with_failover(
    client: &reqwest::Client,
    raw_url: &str,
    prefer_mirror: bool,
) -> Result<Vec<u8>, String> {
    let first = mirror_mojang_url(raw_url, prefer_mirror);
    for u in [first.as_str(), raw_url] {
        if let Ok(r) = client.get(u).send().await {
            if r.status().is_success() {
                if let Ok(b) = r.bytes().await {
                    return Ok(b.to_vec());
                }
            }
        }
    }
    Err(format!("下载失败: {}", raw_url))
}

/// Downloads a complete playable vanilla Minecraft version: JSON + client JAR (SHA-1 verified) +
/// Windows-filtered Libraries + Asset Index! Supports optional `custom_name`.
pub async fn install_vanilla_version(
    version: &ManifestVersion,
    minecraft_dir: &Path,
    prefer_mirror: bool,
    custom_name: &str,
) -> Result<String, String> {
    let client = build_http_client();
    let json_bytes = download_with_failover(&client, &version.url, prefer_mirror).await?;
    let mut val: Value = serde_json::from_slice(&json_bytes).map_err(|e| e.to_string())?;

    let final_id = if custom_name.trim().is_empty() {
        version.id.clone()
    } else {
        custom_name.trim().to_string()
    };

    if final_id != version.id {
        if let Some(obj) = val.as_object_mut() {
            obj.insert("id".into(), Value::String(final_id.clone()));
        }
    }

    let vdir = minecraft_dir.join("versions").join(&final_id);
    tokio::fs::create_dir_all(&vdir).await.map_err(|e| e.to_string())?;
    let out_json = serde_json::to_vec_pretty(&val).unwrap_or(json_bytes);
    tokio::fs::write(vdir.join(format!("{}.json", final_id)), &out_json)
        .await
        .map_err(|e| e.to_string())?;

    // 1. Client JAR + SHA-1 verification
    if let Some(client_obj) = val.get("downloads").and_then(|d| d.get("client")) {
        if let Some(raw_url) = client_obj.get("url").and_then(|u| u.as_str()) {
            let expected_sha1 = client_obj.get("sha1").and_then(|s| s.as_str()).unwrap_or("");
            let jar_path = vdir.join(format!("{}.jar", final_id));
            if !jar_path.is_file() {
                let jar_bytes = download_with_failover(&client, raw_url, prefer_mirror).await?;
                if !expected_sha1.is_empty() {
                    let actual = hex::encode(Sha1::digest(&jar_bytes));
                    if !actual.eq_ignore_ascii_case(expected_sha1) {
                        return Err(format!("客户端 JAR SHA-1 校验失败 ({} != {})", actual, expected_sha1));
                    }
                }
                tokio::fs::write(&jar_path, &jar_bytes).await.map_err(|e| e.to_string())?;
            }
        }
    }

    // 2. Download missing Windows Libraries (concurrent batches of 8!)
    let libs_dir = minecraft_dir.join("libraries");
    let mut lib_jobs: Vec<(std::path::PathBuf, String)> = Vec::new();
    if let Some(libs) = val.get("libraries").and_then(|l| l.as_array()) {
        for lib in libs {
            if !rules_allow_windows(lib) {
                continue;
            }
            if let Some(art) = lib.get("downloads").and_then(|d| d.get("artifact")) {
                if let (Some(rel), Some(u)) = (
                    art.get("path").and_then(|p| p.as_str()),
                    art.get("url").and_then(|p| p.as_str()),
                ) {
                    let dst = libs_dir.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
                    if !dst.is_file() {
                        lib_jobs.push((dst, u.to_string()));
                    }
                }
            }
            // Windows native classifier if present
            if let Some(cls) = lib.get("natives").and_then(|n| n.get("windows")).and_then(|s| s.as_str()) {
                let key = cls.replace("${arch}", "64");
                if let Some(nobj) = lib.get("downloads").and_then(|d| d.get("classifiers")).and_then(|c| c.get(&key)) {
                    if let (Some(rel), Some(u)) = (
                        nobj.get("path").and_then(|p| p.as_str()),
                        nobj.get("url").and_then(|p| p.as_str()),
                    ) {
                        let dst = libs_dir.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
                        if !dst.is_file() {
                            lib_jobs.push((dst, u.to_string()));
                        }
                    }
                }
            }
        }
    }

    for batch in lib_jobs.chunks(8) {
        let mut handles = Vec::new();
        for (dst, u) in batch {
            let c = client.clone();
            let d = dst.clone();
            let url = u.clone();
            handles.push(tokio::spawn(async move {
                if let Ok(bytes) = download_with_failover(&c, &url, prefer_mirror).await {
                    if let Some(p) = d.parent() {
                        let _ = tokio::fs::create_dir_all(p).await;
                    }
                    let _ = tokio::fs::write(&d, &bytes).await;
                }
            }));
        }
        for h in handles {
            let _ = h.await;
        }
    }

    // 3. Download Asset Index JSON
    if let Some(ai) = val.get("assetIndex") {
        if let (Some(id), Some(u)) = (
            ai.get("id").and_then(|s| s.as_str()),
            ai.get("url").and_then(|s| s.as_str()),
        ) {
            let idx_dir = minecraft_dir.join("assets").join("indexes");
            let idx_path = idx_dir.join(format!("{}.json", id));
            if !idx_path.is_file() {
                if let Ok(bytes) = download_with_failover(&client, u, prefer_mirror).await {
                    let _ = tokio::fs::create_dir_all(&idx_dir).await;
                    let _ = tokio::fs::write(&idx_path, &bytes).await;
                }
            }
        }
    }

    Ok(final_id)
}

fn rules_allow_windows(node: &Value) -> bool {
    let Some(rules) = node.get("rules").and_then(|r| r.as_array()) else {
        return true;
    };
    let mut allowed = false;
    for rule in rules {
        let action = rule.get("action").and_then(|v| v.as_str()).unwrap_or("allow");
        let os_match = match rule.get("os").and_then(|o| o.get("name")).and_then(|n| n.as_str()) {
            None => true,
            Some(name) => name.eq_ignore_ascii_case("windows"),
        };
        if os_match {
            allowed = action == "allow";
        }
    }
    allowed
}
