use crate::core::dl_cancel::{CancelSignal, CANCELLED_ERR};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Arc;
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
        .user_agent("TsuruLauncher-Rust/2.0.0 (+https://github.com/linyizhiyao/TsuruLauncher-Rust)")
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(20))
        .build()
        .unwrap_or_else(|_| Client::new())
}

/// Long-running download client (connect + read timeout, no short total cap for large JARs/modpacks!).
pub fn build_download_client() -> Client {
    Client::builder()
        .user_agent("TsuruLauncher-Rust/2.0.0 (+https://github.com/linyizhiyao/TsuruLauncher-Rust)")
        .connect_timeout(Duration::from_secs(15))
        .read_timeout(Duration::from_secs(45))
        .build()
        .unwrap_or_else(|_| Client::new())
}

fn modrinth_endpoints(prefer_mcim: bool, custom_api: &str) -> Vec<(String, String)> {
    let mut list: Vec<(String, String)> = Vec::new();
    let trimmed = custom_api.trim().trim_end_matches('/');
    let is_custom = !trimmed.is_empty()
        && !trimmed.eq_ignore_ascii_case(OFFICIAL_API)
        && !trimmed.eq_ignore_ascii_case(MCIM_API);
    if is_custom {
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
    let sort_field = match filter.sort.as_str() {
        "downloads" => "6", // TotalDownloads
        "updated" => "3",   // LastUpdated
        _ => "2",           // Popularity / Relevance
    };
    let mut query_params = vec![
        ("gameId", "432".to_string()),
        ("classId", kind.curseforge_class_id().to_string()),
        ("pageSize", limit.to_string()),
        ("index", filter.offset.to_string()),
        ("sortField", sort_field.to_string()),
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

    let total_hits = root
        .get("pagination")
        .and_then(|p| p.get("totalCount"))
        .and_then(|n| n.as_u64())
        .unwrap_or(hits.len() as u64);

    Ok(SearchResult {
        total_hits,
        hits,
        source_label: "CurseForge 官方".into(),
    })
}

async fn fetch_curseforge_detail_and_versions(
    mod_id: &str,
    api_key: &str,
) -> Result<(ProjectDetail, Vec<ProjectVersion>), String> {
    let key = api_key.trim();
    if key.is_empty() {
        return Err("查看 CurseForge 详情需要在「设置 -> 下载与镜像」填写 CurseForge API Key".into());
    }
    let client = build_http_client();
    let m_url = format!("https://api.curseforge.com/v1/mods/{}", mod_id);
    let d_url = format!("https://api.curseforge.com/v1/mods/{}/description", mod_id);
    let f_url = format!("https://api.curseforge.com/v1/mods/{}/files?pageSize=30", mod_id);

    let (m_res, d_res, f_res) = tokio::join!(
        client.get(&m_url).header("x-api-key", key).send(),
        client.get(&d_url).header("x-api-key", key).send(),
        client.get(&f_url).header("x-api-key", key).send()
    );
    let mr = m_res.map_err(|e| format!("CurseForge 详情请求失败: {}", e))?;
    if !mr.status().is_success() {
        return Err(format!("CurseForge 返回 HTTP {}", mr.status().as_u16()));
    }
    let mv: Value = mr.json().await.map_err(|e| e.to_string())?;
    let data = mv.get("data").unwrap_or(&mv);

    let body_html = if let Ok(dr) = d_res {
        dr.json::<Value>()
            .await
            .ok()
            .and_then(|v| v.get("data").and_then(|s| s.as_str()).map(|s| s.to_string()))
            .unwrap_or_default()
    } else {
        String::new()
    };

    let detail = ProjectDetail {
        project_id: format!("cf:{}", mod_id),
        slug: data.get("slug").and_then(|s| s.as_str()).unwrap_or("").to_string(),
        title: data.get("name").and_then(|s| s.as_str()).unwrap_or("Unknown").to_string(),
        description: data.get("summary").and_then(|s| s.as_str()).unwrap_or("").to_string(),
        body: if body_html.is_empty() {
            data.get("summary").and_then(|s| s.as_str()).unwrap_or("").to_string()
        } else {
            body_html
        },
        icon_url: data.get("logo").and_then(|l| l.get("thumbnailUrl")).and_then(|s| s.as_str()).map(|s| s.to_string()),
        downloads: data.get("downloadCount").and_then(|n| n.as_u64()).unwrap_or(0),
        followers: data.get("thumbsUpCount").and_then(|n| n.as_u64()).unwrap_or(0),
        categories: data.get("categories").and_then(|c| c.as_array()).map(|arr| {
            arr.iter().filter_map(|x| x.get("name").and_then(|s| s.as_str()).map(|s| s.to_string())).collect()
        }).unwrap_or_default(),
        loaders: Vec::new(),
        game_versions: Vec::new(),
        client_side: "optional".into(),
        server_side: "optional".into(),
        license: "CurseForge".into(),
        source_url: data.get("links").and_then(|l| l.get("sourceUrl")).and_then(|s| s.as_str()).filter(|s| !s.is_empty()).map(|s| s.to_string()),
        issues_url: data.get("links").and_then(|l| l.get("issuesUrl")).and_then(|s| s.as_str()).filter(|s| !s.is_empty()).map(|s| s.to_string()),
        wiki_url: data.get("links").and_then(|l| l.get("wikiUrl")).and_then(|s| s.as_str()).filter(|s| !s.is_empty()).map(|s| s.to_string()),
        discord_url: None,
        project_url: data.get("links").and_then(|l| l.get("websiteUrl")).and_then(|s| s.as_str()).unwrap_or("https://www.curseforge.com").to_string(),
        published: data.get("dateCreated").and_then(|s| s.as_str()).map(|s| s.chars().take(10).collect()).unwrap_or_default(),
        updated: data.get("dateModified").and_then(|s| s.as_str()).map(|s| s.chars().take(10).collect()).unwrap_or_default(),
        gallery: data.get("screenshots").and_then(|a| a.as_array()).map(|arr| {
            arr.iter().take(6).filter_map(|g| {
                let url = g.get("url").and_then(|s| s.as_str())?.to_string();
                let title = g.get("title").and_then(|s| s.as_str()).unwrap_or("").to_string();
                Some(GalleryImage { url, title })
            }).collect()
        }).unwrap_or_default(),
    };

    let mut versions = Vec::new();
    if let Ok(fr) = f_res {
        if fr.status().is_success() {
            if let Ok(fv) = fr.json::<Value>().await {
                if let Some(arr) = fv.get("data").and_then(|d| d.as_array()) {
                    for f in arr {
                        let url = f.get("downloadUrl").and_then(|s| s.as_str()).unwrap_or("").to_string();
                        let fname = f.get("fileName").and_then(|s| s.as_str()).unwrap_or("").to_string();
                        if url.is_empty() || fname.is_empty() {
                            continue;
                        }
                        let gvs = json_str_vec(f.get("gameVersions"));
                        let mut loaders = Vec::new();
                        let mut mc_vers = Vec::new();
                        for g in gvs {
                            let low = g.to_ascii_lowercase();
                            if matches!(low.as_str(), "fabric" | "forge" | "neoforge" | "quilt") {
                                loaders.push(low);
                            } else if g.starts_with("1.") || g.starts_with("2") {
                                mc_vers.push(g);
                            }
                        }
                        let vtype = match f.get("releaseType").and_then(|n| n.as_u64()).unwrap_or(1) {
                            2 => "beta",
                            3 => "alpha",
                            _ => "release",
                        };
                        versions.push(ProjectVersion {
                            id: f.get("id").and_then(|n| n.as_u64()).unwrap_or(0).to_string(),
                            name: f.get("displayName").and_then(|s| s.as_str()).unwrap_or(&fname).to_string(),
                            version_number: fname.clone(),
                            version_type: vtype.into(),
                            game_versions: mc_vers,
                            loaders,
                            downloads: f.get("downloadCount").and_then(|n| n.as_u64()).unwrap_or(0),
                            date_published: f.get("fileDate").and_then(|s| s.as_str()).map(|s| s.chars().take(10).collect()).unwrap_or_default(),
                            primary_file_url: url,
                            primary_filename: fname,
                            file_size: f.get("fileLength").and_then(|n| n.as_u64()).unwrap_or(0),
                            required_dep_ids: Vec::new(),
                        });
                    }
                }
            }
        }
    }
    Ok((detail, versions))
}

/// Fetches full project detail + downloadable versions list for Modrinth OR CurseForge (`cf:<id>`)!
pub async fn fetch_project_detail_and_versions(
    project_id: &str,
    prefer_mcim: bool,
    custom_api: &str,
    cf_api_key: &str,
) -> Result<(ProjectDetail, Vec<ProjectVersion>), String> {
    if let Some(cf_id) = project_id.strip_prefix("cf:") {
        return fetch_curseforge_detail_and_versions(cf_id, cf_api_key).await;
    }
    let client = build_http_client();
    let endpoints = modrinth_endpoints(prefer_mcim, custom_api);
    let mut last_err = String::new();

    let mut pv_opt: Option<(String, Value)> = None;
    for (base, _) in &endpoints {
        let p_url = format!("{}/project/{}", base, project_id);
        match client.get(&p_url).send().await {
            Ok(pr) if pr.status().is_success() => match pr.json::<Value>().await {
                Ok(pv) => {
                    pv_opt = Some((base.clone(), pv));
                    break;
                }
                Err(_) => last_err = "详情 JSON 解析失败".into(),
            },
            Ok(pr) => last_err = format!("详情 HTTP {}", pr.status().as_u16()),
            Err(_) => last_err = "请求项目详情超时".into(),
        }
    }

    let Some((_hit_base, pv)) = pv_opt else {
        return Err(last_err);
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

    // Fast path: Modrinth `/project/{id}` already returns all version IDs (oldest -> newest).
    // Batch-fetching only the latest 40 via `/versions?ids=[...]` is ~30x faster (1.3s vs 40s timeout on MCIM!).
    let all_ver_ids = json_str_vec(pv.get("versions"));
    let latest_ids: Vec<&str> = all_ver_ids
        .iter()
        .rev()
        .take(40)
        .map(|s| s.as_str())
        .collect();

    let mut raw_versions: Vec<Value> = Vec::new();
    if !latest_ids.is_empty() {
        if let Ok(ids_json) = serde_json::to_string(&latest_ids) {
            for (base, _) in &endpoints {
                let batch_url = format!("{}/versions", base);
                if let Ok(vr) = client
                    .get(&batch_url)
                    .query(&[("ids", ids_json.as_str())])
                    .send()
                    .await
                {
                    if vr.status().is_success() {
                        if let Ok(arr) = vr.json::<Vec<Value>>().await {
                            if !arr.is_empty() {
                                raw_versions = arr;
                                break;
                            }
                        }
                    }
                }
            }
        }
    }

    // Fallback if `/versions?ids=...` returned empty or project JSON lacked `versions` array
    if raw_versions.is_empty() {
        for (base, _) in &endpoints {
            let v_url = format!("{}/project/{}/version?include_changelog=false", base, project_id);
            if let Ok(vr) = client.get(&v_url).send().await {
                if vr.status().is_success() {
                    if let Ok(arr) = vr.json::<Vec<Value>>().await {
                        if !arr.is_empty() {
                            raw_versions = arr.into_iter().take(40).collect();
                            break;
                        }
                    }
                }
            }
        }
    }

    // Sort newest first by full ISO `date_published` timestamp (batch `/versions?ids=...` is unordered)
    raw_versions.sort_by(|a, b| {
        let da = a.get("date_published").and_then(|s| s.as_str()).unwrap_or("");
        let db = b.get("date_published").and_then(|s| s.as_str()).unwrap_or("");
        db.cmp(da)
    });

    let mut versions = Vec::new();
    for v in raw_versions.into_iter().take(40) {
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
                    .filter_map(|d| {
                        if let Some(vid) = d.get("version_id").and_then(|s| s.as_str()).filter(|s| !s.is_empty()) {
                            Some(format!("ver:{}", vid))
                        } else {
                            d.get("project_id").and_then(|s| s.as_str()).filter(|s| !s.is_empty()).map(|s| s.to_string())
                        }
                    })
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

    Ok((detail, versions))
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
    install_specific_file_streamed(file_url, filename, kind, target_dir, prefer_mcim, |_, _, _| {}).await
}

/// Streams a specific file URL with live byte-level progress & KB/s speed callback + MCIM failover.
pub async fn install_specific_file_streamed<F>(
    file_url: &str,
    filename: &str,
    kind: ProjectKind,
    target_dir: &Path,
    prefer_mcim: bool,
    on_progress: F,
) -> Result<PathBuf, String>
where
    F: FnMut(u64, u64, f64),
{
    install_specific_file_streamed_cancellable(
        file_url,
        filename,
        kind,
        target_dir,
        prefer_mcim,
        CancelSignal::new(),
        on_progress,
    )
    .await
}

/// Streams a specific file URL with live progress, instant cancellation, and atomic `.part` swap.
pub async fn install_specific_file_streamed_cancellable<F>(
    file_url: &str,
    filename: &str,
    kind: ProjectKind,
    target_dir: &Path,
    prefer_mcim: bool,
    cancel: Arc<CancelSignal>,
    mut on_progress: F,
) -> Result<PathBuf, String>
where
    F: FnMut(u64, u64, f64),
{
    cancel.check()?;
    let client = build_download_client();
    let mirrored = file_url.replace("https://cdn.modrinth.com", "https://mod.mcimirror.top");
    let urls: Vec<&str> = if mirrored == file_url {
        vec![file_url]
    } else if prefer_mcim {
        vec![mirrored.as_str(), file_url]
    } else {
        vec![file_url, mirrored.as_str()]
    };

    let mut last_err = String::new();
    for u in urls {
        cancel.check()?;
        let send_res = tokio::select! {
            _ = cancel.cancelled() => return Err(CANCELLED_ERR.into()),
            r = client.get(u).send() => r,
        };
        match send_res {
            Ok(mut r) if r.status().is_success() => {
                let total = r.content_length().unwrap_or(0);
                let mut buf = Vec::with_capacity(if total > 0 && total < 64 * 1024 * 1024 { total as usize } else { 65536 });
                let started = std::time::Instant::now();
                let mut last_emit = std::time::Instant::now();
                let mut stream_ok = true;
                loop {
                    let next = tokio::select! {
                        _ = cancel.cancelled() => return Err(CANCELLED_ERR.into()),
                        c = r.chunk() => c,
                    };
                    match next {
                        Ok(Some(ch)) => {
                            buf.extend_from_slice(&ch);
                            if last_emit.elapsed().as_millis() >= 90 {
                                let secs = started.elapsed().as_secs_f64().max(0.05);
                                let kbps = (buf.len() as f64 / 1024.0) / secs;
                                on_progress(buf.len() as u64, total, kbps);
                                last_emit = std::time::Instant::now();
                            }
                        }
                        Ok(None) => break,
                        Err(e) => {
                            last_err = e.to_string();
                            stream_ok = false;
                            break;
                        }
                    }
                }
                if stream_ok {
                    cancel.check()?;
                    let secs = started.elapsed().as_secs_f64().max(0.05);
                    on_progress(buf.len() as u64, total.max(buf.len() as u64), (buf.len() as f64 / 1024.0) / secs);
                    let dest_dir = target_dir.join(kind.install_subdir());
                    tokio::fs::create_dir_all(&dest_dir).await.map_err(|e| e.to_string())?;
                    let safe_name = Path::new(filename)
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("resource.bin");
                    let out_path = dest_dir.join(safe_name);
                    let part_path = dest_dir.join(format!("{}.tsuru.part", safe_name));
                    if let Err(e) = tokio::fs::write(&part_path, &buf).await {
                        let _ = tokio::fs::remove_file(&part_path).await;
                        return Err(e.to_string());
                    }
                    if let Err(e) = tokio::fs::rename(&part_path, &out_path).await {
                        let _ = tokio::fs::remove_file(&out_path).await;
                        if let Err(e2) = tokio::fs::rename(&part_path, &out_path).await {
                            let _ = tokio::fs::remove_file(&part_path).await;
                            return Err(format!("写入文件失败: {} / {}", e, e2));
                        }
                    }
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

/// Downloads a required Modrinth dependency matching target `mc_version` & `loader` (or exact `ver:<id>`).
pub async fn install_latest_file(
    project_or_ver_id: &str,
    kind: ProjectKind,
    target_dir: &Path,
    prefer_mcim: bool,
    custom_api: &str,
    mc_version: &str,
    loader: &str,
) -> Result<PathBuf, String> {
    let client = build_http_client();
    let endpoints = modrinth_endpoints(prefer_mcim, custom_api);
    let mut file_info: Option<VersionFile> = None;
    let mut last_err = String::new();

    let valid_slug_id = |s: &str| -> bool {
        !s.is_empty()
            && s.len() <= 64
            && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    };

    if let Some(ver_id) = project_or_ver_id.strip_prefix("ver:") {
        if !valid_slug_id(ver_id) {
            return Err("无效的 Modrinth 版本 ID".into());
        }
        for (base, _) in &endpoints {
            let url = format!("{}/version/{}", base, ver_id);
            match client.get(&url).send().await {
                Ok(r) if r.status().is_success() => {
                    if let Ok(v) = r.json::<VersionEntry>().await {
                        file_info = v.files.iter().find(|f| f.primary).cloned().or_else(|| v.files.into_iter().next());
                        break;
                    }
                }
                Ok(r) => last_err = format!("HTTP {}", r.status().as_u16()),
                Err(e) => last_err = e.to_string(),
            }
        }
    } else {
        if !valid_slug_id(project_or_ver_id) {
            return Err("无效的 Modrinth 项目 ID".into());
        }
        let mut params: Vec<(&str, String)> = vec![("include_changelog", "false".to_string())];
        let l_clean = loader.trim().to_ascii_lowercase();
        let mut has_filter = false;
        // Only apply Mod loader filter for Mods (Shaders / ResourcePacks / Datapacks use different loaders on Modrinth!)
        if kind == ProjectKind::Mod && matches!(l_clean.as_str(), "fabric" | "forge" | "neoforge" | "quilt") {
            params.push(("loaders", format!(r#"["{}"]"#, l_clean)));
            has_filter = true;
        }
        if !mc_version.trim().is_empty() && kind != ProjectKind::Shader {
            params.push(("game_versions", format!(r#"["{}"]"#, mc_version.trim())));
            has_filter = true;
        }

        // Try filtered `/project/{id}/version` first when loader or mc_version is known
        if has_filter {
            for (base, _) in &endpoints {
                let url = format!("{}/project/{}/version", base, project_or_ver_id);
                match client.get(&url).query(&params).send().await {
                    Ok(r) if r.status().is_success() => {
                        if let Ok(versions) = r.json::<Vec<VersionEntry>>().await {
                            if let Some(v) = versions.into_iter().next() {
                                file_info = v.files.iter().find(|f| f.primary).cloned().or_else(|| v.files.into_iter().next());
                                break;
                            }
                            last_err = format!("当前 {} {} 暂无兼容版本", loader, mc_version);
                            break;
                        }
                    }
                    Ok(r) => last_err = format!("HTTP {}", r.status().as_u16()),
                    Err(e) => last_err = e.to_string(),
                }
            }
        }

        // Unfiltered fallback: NEVER download an incompatible Mod JAR when strict loader/MC filters returned empty!
        // Only fall back for non-Mod assets (e.g. Shaders/ResourcePacks) or when no filter was specified.
        let allow_unfiltered = kind != ProjectKind::Mod || !has_filter;
        if file_info.is_none() && allow_unfiltered {
            'batch: for (base, _) in &endpoints {
                let p_url = format!("{}/project/{}", base, project_or_ver_id);
                let Ok(pr) = client.get(&p_url).send().await else { continue };
                if !pr.status().is_success() {
                    last_err = format!("HTTP {}", pr.status().as_u16());
                    continue;
                }
                let Ok(pv) = pr.json::<Value>().await else { continue };
                let ids: Vec<String> = json_str_vec(pv.get("versions")).into_iter().rev().take(6).collect();
                if ids.is_empty() {
                    continue;
                }
                if let Ok(ids_json) = serde_json::to_string(&ids) {
                    let b_url = format!("{}/versions", base);
                    if let Ok(vr) = client.get(&b_url).query(&[("ids", ids_json.as_str())]).send().await {
                        if vr.status().is_success() {
                            if let Ok(mut arr) = vr.json::<Vec<Value>>().await {
                                arr.sort_by(|a, b| {
                                    let da = a.get("date_published").and_then(|s| s.as_str()).unwrap_or("");
                                    let db = b.get("date_published").and_then(|s| s.as_str()).unwrap_or("");
                                    db.cmp(da)
                                });
                                for v in arr {
                                    if let Ok(ve) = serde_json::from_value::<VersionEntry>(v) {
                                        if let Some(f) = ve.files.iter().find(|f| f.primary).cloned().or_else(|| ve.files.into_iter().next()) {
                                            file_info = Some(f);
                                            break 'batch;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let file = file_info.ok_or_else(|| format!("未找到可下载版本: {}", last_err))?;
    install_specific_file(&file.url, &file.filename, kind, target_dir, prefer_mcim).await
}

#[derive(Debug, Clone, Serialize)]
pub struct ResolvedDependency {
    pub dep_ref: String,
    pub project_id: String,
    pub slug: String,
    pub title: String,
    pub icon_url: Option<String>,
    pub already_installed: bool,
}

/// Batch-resolves Modrinth `required_dep_ids` (supporting both `<project_id>` and `ver:<version_id>`)
/// in at most 2 fast HTTP calls so the Install Picker can render an interactive dependency checklist!
pub async fn resolve_modrinth_dependencies(
    dep_refs: &[String],
    installed_mod_ids: &[String],
    prefer_mcim: bool,
    custom_api: &str,
) -> Vec<ResolvedDependency> {
    if dep_refs.is_empty() {
        return Vec::new();
    }
    let client = build_http_client();
    let endpoints = modrinth_endpoints(prefer_mcim, custom_api);

    let mut ver_ids: Vec<String> = Vec::new();
    let mut ver_to_proj: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    let mut proj_ids: Vec<String> = Vec::new();

    for r in dep_refs.iter().take(12) {
        if let Some(vid) = r.strip_prefix("ver:") {
            ver_ids.push(vid.to_string());
        } else if !r.trim().is_empty() {
            proj_ids.push(r.trim().to_string());
        }
    }

    if !ver_ids.is_empty() {
        if let Ok(ids_json) = serde_json::to_string(&ver_ids) {
            for (base, _) in &endpoints {
                let url = format!("{}/versions", base);
                if let Ok(resp) = client.get(&url).query(&[("ids", ids_json.as_str())]).send().await {
                    if resp.status().is_success() {
                        if let Ok(arr) = resp.json::<Vec<Value>>().await {
                            for v in arr {
                                let vid = v.get("id").and_then(|s| s.as_str()).unwrap_or("");
                                let pid = v.get("project_id").and_then(|s| s.as_str()).unwrap_or("");
                                if !vid.is_empty() && !pid.is_empty() {
                                    ver_to_proj.insert(vid.to_string(), pid.to_string());
                                    if !proj_ids.iter().any(|x| x == pid) {
                                        proj_ids.push(pid.to_string());
                                    }
                                }
                            }
                            break;
                        }
                    }
                }
            }
        }
    }

    let mut proj_meta: std::collections::HashMap<String, (String, String, Option<String>)> = std::collections::HashMap::new();
    if !proj_ids.is_empty() {
        if let Ok(ids_json) = serde_json::to_string(&proj_ids) {
            for (base, _) in &endpoints {
                let url = format!("{}/projects", base);
                if let Ok(resp) = client.get(&url).query(&[("ids", ids_json.as_str())]).send().await {
                    if resp.status().is_success() {
                        if let Ok(arr) = resp.json::<Vec<Value>>().await {
                            for p in arr {
                                let pid = p.get("id").and_then(|s| s.as_str()).unwrap_or("").to_string();
                                let slug = p.get("slug").and_then(|s| s.as_str()).unwrap_or("").to_string();
                                let title = p.get("title").and_then(|s| s.as_str()).unwrap_or(&slug).to_string();
                                let icon = p.get("icon_url").and_then(|s| s.as_str()).map(|s| s.to_string());
                                if !pid.is_empty() {
                                    proj_meta.insert(pid, (slug, title, icon));
                                }
                            }
                            break;
                        }
                    }
                }
            }
        }
    }

    let inst_low: Vec<String> = installed_mod_ids.iter().map(|s| s.to_ascii_lowercase()).collect();
    let mut out = Vec::new();
    let mut seen_proj: std::collections::HashSet<String> = std::collections::HashSet::new();
    for r in dep_refs.iter().take(12) {
        let pid = if let Some(vid) = r.strip_prefix("ver:") {
            ver_to_proj.get(vid).cloned().unwrap_or_default()
        } else {
            r.trim().to_string()
        };
        if pid.is_empty() || !seen_proj.insert(pid.clone()) {
            continue;
        }
        let (slug, title, icon_url) = proj_meta
            .get(&pid)
            .cloned()
            .unwrap_or_else(|| (pid.clone(), pid.clone(), None));
        let slug_low = slug.to_ascii_lowercase();
        let slug_us = slug_low.replace('-', "_");
        let already_installed = inst_low.iter().any(|m| {
            m == &slug_low
                || m == &slug_us
                || (slug_low == "fabric-api" && (m == "fabric" || m == "fabric-api"))
        });
        out.push(ResolvedDependency {
            dep_ref: r.clone(),
            project_id: pid,
            slug,
            title,
            icon_url,
            already_installed,
        });
    }
    out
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
