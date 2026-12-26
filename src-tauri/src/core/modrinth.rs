use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::Duration;

const OFFICIAL_API: &str = "https://api.modrinth.com/v2";
const MCIM_API: &str = "https://mod.mcimirror.top/modrinth/v2";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectKind {
    Mod,
    Modpack,
    ResourcePack,
    Shader,
    Datapack,
}

impl ProjectKind {
    pub fn api_slug(self) -> &'static str {
        match self {
            Self::Mod => "mod",
            Self::Modpack => "modpack",
            Self::ResourcePack => "resourcepack",
            Self::Shader => "shader",
            Self::Datapack => "datapack",
        }
    }

    pub fn curseforge_class_id(self) -> u32 {
        match self {
            Self::Mod => 6,
            Self::Modpack => 4471,
            Self::ResourcePack => 12,
            Self::Shader => 6552,
            Self::Datapack => 6945,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Mod => "模组",
            Self::Modpack => "整合包",
            Self::ResourcePack => "资源包",
            Self::Shader => "光影",
            Self::Datapack => "数据包",
        }
    }

    pub fn install_subdir(self) -> &'static str {
        match self {
            Self::Mod => "mods",
            Self::Modpack => "modpacks",
            Self::ResourcePack => "resourcepacks",
            Self::Shader => "shaderpacks",
            Self::Datapack => "datapacks",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResourceSource {
    Modrinth,
    CurseForge,
}

#[derive(Debug, Clone, Default)]
pub struct SearchFilter {
    pub query: String,
    pub category: String,     // e.g. "optimization", "technology", ""
    pub env: String,          // "all" | "client" | "server"
    pub game_version: String, // e.g. "1.21.4" | "1.20.1" | ""
    pub sort: String,         // "downloads" | "relevance" | "follows" | "newest"
    pub offset: usize,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModrinthHit {
    pub project_id: String,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub author: String,
    pub downloads: u64,
    #[serde(default)]
    pub icon_url: Option<String>,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub latest_version: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SearchResponse {
    hits: Vec<ModrinthHit>,
    #[serde(default)]
    total_hits: u64,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize)]
pub struct SearchResult {
    pub hits: Vec<ModrinthHit>,
    pub total_hits: u64,
    pub source_label: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize)]
pub struct GalleryImage {
    pub url: String,
    pub title: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize)]
pub struct ProjectDetail {
    pub project_id: String,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub body: String,
    pub downloads: u64,
    pub followers: u64,
    pub icon_url: Option<String>,
    pub categories: Vec<String>,
    pub loaders: Vec<String>,
    pub game_versions: Vec<String>,
    pub client_side: String,
    pub server_side: String,
    pub license: String,
    pub published: String,
    pub updated: String,
    pub gallery: Vec<GalleryImage>,
    pub source_url: Option<String>,
    pub issues_url: Option<String>,
    pub wiki_url: Option<String>,
    pub discord_url: Option<String>,
    pub project_url: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize)]
pub struct ProjectVersion {
    pub id: String,
    pub name: String,
    pub version_number: String,
    pub version_type: String,
    pub game_versions: Vec<String>,
    pub loaders: Vec<String>,
    pub downloads: u64,
    pub date_published: String,
    pub primary_file_url: String,
    pub primary_filename: String,
    pub file_size: u64,
    pub required_dep_ids: Vec<String>,
}

pub fn build_http_client() -> Client {
    Client::builder()
        .user_agent("TsuruLauncher-Rust/1.2.0 (+https://github.com/linyizhiyao/TsuruLauncher-Rust)")
        .timeout(Duration::from_secs(14))
        .build()
        .unwrap_or_else(|_| Client::new())
}

fn modrinth_endpoints(prefer_mcim: bool, custom_api: &str) -> Vec<(String, String)> {
    let mut list = Vec::new();
    let trimmed = custom_api.trim().trim_end_matches('/');
    if !trimmed.is_empty() {
        list.push((trimmed.to_string(), "自定义 Modrinth 镜像".into()));
    }
    if prefer_mcim {
        list.push((MCIM_API.into(), "MCIM 国内镜像".into()));
        list.push((OFFICIAL_API.into(), "Modrinth 官方".into()));
    } else {
        list.push((OFFICIAL_API.into(), "Modrinth 官方".into()));
        list.push((MCIM_API.into(), "MCIM 国内镜像".into()));
    }
    list
}

fn build_facets_json(kind: ProjectKind, filter: &SearchFilter) -> String {
    let mut groups: Vec<Vec<String>> = vec![vec![format!("project_type:{}", kind.api_slug())]];
    if !filter.category.trim().is_empty() {
        groups.push(vec![format!("categories:{}", filter.category.trim())]);
    }
    if !filter.game_version.trim().is_empty() {
        let gv = filter.game_version.trim();
        let expanded: Vec<String> = match gv {
            "1.21" => vec!["1.21", "1.21.1", "1.21.2", "1.21.3", "1.21.4", "1.21.5"].into_iter().map(|v| format!("versions:{}", v)).collect(),
            "1.20" => vec!["1.20", "1.20.1", "1.20.2", "1.20.4", "1.20.6"].into_iter().map(|v| format!("versions:{}", v)).collect(),
            "1.19" => vec!["1.19", "1.19.2", "1.19.3", "1.19.4"].into_iter().map(|v| format!("versions:{}", v)).collect(),
            "1.18" => vec!["1.18", "1.18.1", "1.18.2"].into_iter().map(|v| format!("versions:{}", v)).collect(),
            "1.17" => vec!["1.17", "1.17.1"].into_iter().map(|v| format!("versions:{}", v)).collect(),
            "1.16" => vec!["1.16.1", "1.16.4", "1.16.5"].into_iter().map(|v| format!("versions:{}", v)).collect(),
            "1.12" => vec!["1.12", "1.12.2"].into_iter().map(|v| format!("versions:{}", v)).collect(),
            other => vec![format!("versions:{}", other)],
        };
        groups.push(expanded);
    }
    match filter.env.as_str() {
        "client" => groups.push(vec!["client_side:required".into(), "client_side:optional".into()]),
        "server" => groups.push(vec!["server_side:required".into(), "server_side:optional".into()]),
        _ => {}
    }
    serde_json::to_string(&groups).unwrap_or_else(|_| format!(r#"[["project_type:{}"]]"#, kind.api_slug()))
}

/// Searches Modrinth (with full facets + sort + MCIM/Official/Custom bidirectional failover) OR CurseForge v1!
pub async fn search_projects_filtered(
    source: ResourceSource,
    kind: ProjectKind,
    filter: SearchFilter,
    limit: usize,
    prefer_mcim: bool,
    custom_api: &str,
    cf_api_key: &str,
) -> Result<SearchResult, String> {
    if source == ResourceSource::CurseForge {
        return search_curseforge(kind, &filter, limit, cf_api_key).await;
    }

    let client = build_http_client();
    let facets = build_facets_json(kind, &filter);
    let sort_index = if filter.sort.is_empty() { "downloads" } else { filter.sort.as_str() };
    let endpoints = modrinth_endpoints(prefer_mcim, custom_api);

    let mut last_err = String::new();
    for (base, label) in endpoints {
        let url = format!("{}/search", base);
        let resp = client
            .get(&url)
            .query(&[
                ("query", filter.query.as_str()),
                ("facets", facets.as_str()),
                ("index", sort_index),
                ("limit", &limit.to_string()),
                ("offset", &filter.offset.to_string()),
            ])
            .send()
            .await;

        match resp {
            Ok(r) if r.status().is_success() => match r.json::<SearchResponse>().await {
                Ok(parsed) => {
                    return Ok(SearchResult {
                        hits: parsed.hits,
                        total_hits: parsed.total_hits,
                        source_label: label,
                    });
                }
                Err(e) => last_err = format!("{} 解析失败: {}", label, e),
            },
            Ok(r) => last_err = format!("{} HTTP {}", label, r.status().as_u16()),
            Err(e) => last_err = format!("{} 网络异常: {}", label, e),
        }
    }

    Err(last_err)
}

async fn search_curseforge(
    kind: ProjectKind,
    filter: &SearchFilter,
    limit: usize,
    api_key: &str,
) -> Result<SearchResult, String> {
    let key = api_key.trim();
    if key.is_empty() {
        return Err("使用 CurseForge 源需要先在「设置 -> 下载与镜像」填写 CurseForge API Key".into());
    }
    let client = build_http_client();
    let mut query_params = vec![
        ("gameId", "432".to_string()),
        ("classId", kind.curseforge_class_id().to_string()),
        ("pageSize", limit.to_string()),
        ("sortField", "2".to_string()), // Popularity
        ("sortOrder", "desc".to_string()),
    ];
    if !filter.query.trim().is_empty() {
        query_params.push(("searchFilter", filter.query.trim().to_string()));
    }
    if !filter.game_version.trim().is_empty() {
        query_params.push(("gameVersion", filter.game_version.trim().to_string()));
    }
    let resp = client
        .get("https://api.curseforge.com/v1/mods/search")
        .header("x-api-key", key)
        .query(&query_params)
        .send()
        .await
        .map_err(|e| format!("CurseForge 网络错误: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!("CurseForge 返回 HTTP {}（请检查 API Key）", resp.status().as_u16()));
    }
    let root: Value = resp.json().await.map_err(|e| e.to_string())?;
    let hits: Vec<ModrinthHit> = root
        .get("data")
        .and_then(|d| d.as_array())
        .map(|arr| {
            arr.iter()
                .map(|m| ModrinthHit {
                    project_id: format!("cf:{}", m.get("id").and_then(|v| v.as_u64()).unwrap_or(0)),
                    slug: m.get("slug").and_then(|s| s.as_str()).unwrap_or("").to_string(),
                    title: m.get("name").and_then(|s| s.as_str()).unwrap_or("Unknown").to_string(),
                    description: m.get("summary").and_then(|s| s.as_str()).unwrap_or("").to_string(),
                    author: m
                        .get("authors")
                        .and_then(|a| a.as_array())
                        .and_then(|a| a.first())
                        .and_then(|o| o.get("name"))
                        .and_then(|s| s.as_str())
                        .unwrap_or("CurseForge")
                        .to_string(),
                    downloads: m.get("downloadCount").and_then(|v| v.as_u64()).unwrap_or(0),
                    icon_url: m
                        .get("logo")
                        .and_then(|l| l.get("thumbnailUrl"))
                        .and_then(|s| s.as_str())
                        .map(|s| s.to_string()),
                    categories: m
                        .get("categories")
                        .and_then(|c| c.as_array())
                        .map(|c| {
                            c.iter()
                                .filter_map(|x| x.get("name").and_then(|s| s.as_str()).map(|s| s.to_string()))
                                .collect()
                        })
                        .unwrap_or_default(),
                    latest_version: None,
                })
                .collect()
        })
        .unwrap_or_default();

    Ok(SearchResult {
        total_hits: hits.len() as u64,
        hits,
        source_label: "CurseForge 官方".into(),
    })
}

/// Fetches full project detail + downloadable versions list for the Resource Detail page!
pub async fn fetch_project_detail_and_versions(
    project_id: &str,
    prefer_mcim: bool,
    custom_api: &str,
) -> Result<(ProjectDetail, Vec<ProjectVersion>), String> {
    let client = build_http_client();
    let endpoints = modrinth_endpoints(prefer_mcim, custom_api);
    let mut last_err = String::new();

    for (base, _) in endpoints {
        let p_url = format!("{}/project/{}", base, project_id);
        let v_url = format!("{}/project/{}/version", base, project_id);

        let (p_res, v_res) = tokio::join!(client.get(&p_url).send(), client.get(&v_url).send());
        let Ok(pr) = p_res else {
            last_err = "请求项目详情超时".into();
            continue;
        };
        if !pr.status().is_success() {
            last_err = format!("详情 HTTP {}", pr.status().as_u16());
            continue;
        }
        let Ok(pv) = pr.json::<Value>().await else {
            last_err = "详情 JSON 解析失败".into();
            continue;
        };

        let slug = pv.get("slug").and_then(|s| s.as_str()).unwrap_or(project_id).to_string();
        let gallery = pv
            .get("gallery")
            .and_then(|g| g.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|item| {
                        let url = item.get("url").and_then(|s| s.as_str())?.to_string();
                        let title = item.get("title").and_then(|s| s.as_str()).unwrap_or("").to_string();
                        Some(GalleryImage { url, title })
                    })
                    .take(6)
                    .collect()
            })
            .unwrap_or_default();

        let detail = ProjectDetail {
            project_id: pv.get("id").and_then(|s| s.as_str()).unwrap_or(project_id).to_string(),
            slug: slug.clone(),
            title: pv.get("title").and_then(|s| s.as_str()).unwrap_or(project_id).to_string(),
            description: pv.get("description").and_then(|s| s.as_str()).unwrap_or("").to_string(),
            body: pv.get("body").and_then(|s| s.as_str()).unwrap_or("").to_string(),
            downloads: pv.get("downloads").and_then(|n| n.as_u64()).unwrap_or(0),
            followers: pv.get("followers").and_then(|n| n.as_u64()).unwrap_or(0),
            icon_url: pv.get("icon_url").and_then(|s| s.as_str()).map(|s| s.to_string()),
            categories: json_str_vec(pv.get("categories")),
            loaders: json_str_vec(pv.get("loaders")),
            game_versions: json_str_vec(pv.get("game_versions")),
            client_side: pv.get("client_side").and_then(|s| s.as_str()).unwrap_or("unknown").to_string(),
            server_side: pv.get("server_side").and_then(|s| s.as_str()).unwrap_or("unknown").to_string(),
            license: pv
                .get("license")
                .and_then(|l| l.get("name").or_else(|| l.get("id")))
                .and_then(|s| s.as_str())
                .unwrap_or("Unknown")
                .to_string(),
            published: pv
                .get("published")
                .and_then(|s| s.as_str())
                .map(|s| s.chars().take(10).collect())
                .unwrap_or_default(),
            updated: pv
                .get("updated")
                .and_then(|s| s.as_str())
                .map(|s| s.chars().take(10).collect())
                .unwrap_or_default(),
            gallery,
            source_url: pv.get("source_url").and_then(|s| s.as_str()).map(|s| s.to_string()),
            issues_url: pv.get("issues_url").and_then(|s| s.as_str()).map(|s| s.to_string()),
            wiki_url: pv.get("wiki_url").and_then(|s| s.as_str()).map(|s| s.to_string()),
            discord_url: pv.get("discord_url").and_then(|s| s.as_str()).map(|s| s.to_string()),
            project_url: format!("https://modrinth.com/project/{}", slug),
        };

        let mut versions = Vec::new();
        if let Ok(vr) = v_res {
            if vr.status().is_success() {
                if let Ok(arr) = vr.json::<Vec<Value>>().await {
                    for v in arr.into_iter().take(40) {
                        let files = v.get("files").and_then(|f| f.as_array());
                        let primary = files.and_then(|fs| {
                            fs.iter()
                                .find(|f| f.get("primary").and_then(|b| b.as_bool()).unwrap_or(false))
                                .or_else(|| fs.first())
                        });
                        let Some(pf) = primary else { continue };
                        let url = pf.get("url").and_then(|s| s.as_str()).unwrap_or("").to_string();
                        let fname = pf.get("filename").and_then(|s| s.as_str()).unwrap_or("").to_string();
                        if url.is_empty() || fname.is_empty() {
                            continue;
                        }
                        let required_dep_ids = v
                            .get("dependencies")
                            .and_then(|d| d.as_array())
                            .map(|ds| {
                                ds.iter()
                                    .filter(|d| d.get("dependency_type").and_then(|s| s.as_str()) == Some("required"))
                                    .filter_map(|d| d.get("project_id").and_then(|s| s.as_str()).map(|s| s.to_string()))
                                    .collect()
                            })
                            .unwrap_or_default();
                        versions.push(ProjectVersion {
                            id: v.get("id").and_then(|s| s.as_str()).unwrap_or("").to_string(),
                            name: v.get("name").and_then(|s| s.as_str()).unwrap_or(&fname).to_string(),
                            version_number: v.get("version_number").and_then(|s| s.as_str()).unwrap_or("").to_string(),
                            version_type: v.get("version_type").and_then(|s| s.as_str()).unwrap_or("release").to_string(),
                            game_versions: json_str_vec(v.get("game_versions")),
                            loaders: json_str_vec(v.get("loaders")),
                            downloads: v.get("downloads").and_then(|n| n.as_u64()).unwrap_or(0),
                            date_published: v
                                .get("date_published")
                                .and_then(|s| s.as_str())
                                .map(|s| s.chars().take(10).collect())
                                .unwrap_or_default(),
                            primary_file_url: url,
                            primary_filename: fname,
                            file_size: pf.get("size").and_then(|n| n.as_u64()).unwrap_or(0),
                            required_dep_ids,
                        });
                    }
                }
            }
        }

        return Ok((detail, versions));
    }

    Err(last_err)
}

fn json_str_vec(v: Option<&Value>) -> Vec<String> {
    v.and_then(|a| a.as_array())
        .map(|arr| arr.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
        .unwrap_or_default()
}

/// Downloads a specific file URL into `<target_dir>/<kind.install_subdir()>/<filename>` with MCIM failover.
pub async fn install_specific_file(
    file_url: &str,
    filename: &str,
    kind: ProjectKind,
    target_dir: &Path,
    prefer_mcim: bool,
) -> Result<PathBuf, String> {
    let client = build_http_client();
    let mirrored = file_url.replace("https://cdn.modrinth.com", "https://mod.mcimirror.top");
    let urls = if prefer_mcim { [mirrored.as_str(), file_url] } else { [file_url, mirrored.as_str()] };

    let mut last_err = String::new();
    for u in urls {
        match client.get(u).send().await {
            Ok(r) if r.status().is_success() => {
                if let Ok(bytes) = r.bytes().await {
                    let dest_dir = target_dir.join(kind.install_subdir());
                    tokio::fs::create_dir_all(&dest_dir).await.map_err(|e| e.to_string())?;
                    let out_path = dest_dir.join(filename);
                    tokio::fs::write(&out_path, &bytes).await.map_err(|e| e.to_string())?;
                    return Ok(out_path);
                }
            }
            Ok(r) => last_err = format!("HTTP {}", r.status().as_u16()),
            Err(e) => last_err = e.to_string(),
        }
    }
    Err(format!("下载失败: {}", last_err))
}

#[derive(Debug, Deserialize)]
struct VersionEntry {
    files: Vec<VersionFile>,
}

#[derive(Debug, Clone, Deserialize)]
struct VersionFile {
    url: String,
    filename: String,
    primary: bool,
}

/// Downloads the latest primary file of a Modrinth project into the target instance folder.
pub async fn install_latest_file(
    project_id: &str,
    kind: ProjectKind,
    target_dir: &Path,
    prefer_mcim: bool,
    custom_api: &str,
) -> Result<PathBuf, String> {
    let client = build_http_client();
    let endpoints = modrinth_endpoints(prefer_mcim, custom_api);
    let mut file_info: Option<VersionFile> = None;
    let mut last_err = String::new();

    for (base, _) in endpoints {
        let url = format!("{}/project/{}/version", base, project_id);
        match client.get(&url).send().await {
            Ok(r) if r.status().is_success() => {
                if let Ok(versions) = r.json::<Vec<VersionEntry>>().await {
                    if let Some(v) = versions.into_iter().next() {
                        file_info = v.files.iter().find(|f| f.primary).cloned().or_else(|| v.files.into_iter().next());
                        break;
                    }
                }
            }
            Ok(r) => last_err = format!("HTTP {}", r.status().as_u16()),
            Err(e) => last_err = e.to_string(),
        }
    }

    let file = file_info.ok_or_else(|| format!("未找到可下载版本: {}", last_err))?;
    install_specific_file(&file.url, &file.filename, kind, target_dir, prefer_mcim).await
}

pub fn format_downloads(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}K", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

/// Fetches a project icon image (with MCIM mirror failover) and decodes to 64x64 RGBA bytes.
pub async fn fetch_icon_rgba(url: &str, prefer_mcim: bool) -> Option<(u32, u32, Vec<u8>)> {
    let client = build_http_client();
    let mirrored = url.replace("https://cdn.modrinth.com", "https://mod.mcimirror.top");
    let urls = if prefer_mcim { [mirrored.as_str(), url] } else { [url, mirrored.as_str()] };
    for u in urls {
        if let Ok(resp) = client.get(u).send().await {
            if resp.status().is_success() {
                if let Ok(bytes) = resp.bytes().await {
                    if let Ok(img) = image::load_from_memory(&bytes) {
                        let thumb = img.thumbnail(64, 64).to_rgba8();
                        let (w, h) = thumb.dimensions();
                        return Some((w, h, thumb.into_raw()));
                    }
                }
            }
        }
    }
    None
}

/// Fetches a project gallery screenshot (thumbnail 320x180 RGBA) with MCIM mirror failover.
pub async fn fetch_gallery_rgba(url: &str, prefer_mcim: bool) -> Option<(u32, u32, Vec<u8>)> {
    let client = build_http_client();
    let mirrored = url.replace("https://cdn.modrinth.com", "https://mod.mcimirror.top");
    let urls = if prefer_mcim { [mirrored.as_str(), url] } else { [url, mirrored.as_str()] };
    for u in urls {
        if let Ok(resp) = client.get(u).send().await {
            if resp.status().is_success() {
                if let Ok(bytes) = resp.bytes().await {
                    if let Ok(img) = image::load_from_memory(&bytes) {
                        let thumb = img.thumbnail(360, 220).to_rgba8();
                        let (w, h) = thumb.dimensions();
                        return Some((w, h, thumb.into_raw()));
                    }
                }
            }
        }
    }
    None
}
