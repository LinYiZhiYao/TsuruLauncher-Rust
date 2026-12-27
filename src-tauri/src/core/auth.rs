use crate::core::config::tsuru_appdata_dir;
use crate::core::minecraft::offline_uuid;
use crate::core::modrinth::build_http_client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::PathBuf;

pub const MS_CLIENT_ID: &str = "00000000402b5328";
pub const MS_REDIRECT_URI: &str = "https://login.live.com/oauth20_desktop.srf";
pub const MS_SCOPE: &str = "XboxLive.signin offline_access";
pub const AUTHLIB_META_URL: &str = "https://authlib-injector.yushi.moe/artifact/latest.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccountKind {
    Offline,
    Microsoft,
    Yggdrasil,
}

impl AccountKind {
    pub fn tag(self) -> &'static str {
        match self {
            Self::Offline => "离线",
            Self::Microsoft => "正版",
            Self::Yggdrasil => "外置",
        }
    }

    pub fn long_label(self) -> &'static str {
        match self {
            Self::Offline => "离线账户",
            Self::Microsoft => "正版账户",
            Self::Yggdrasil => "外置账户",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub username: String,
    pub uuid: String,
    pub kind: AccountKind,
    #[serde(default)]
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: String,
    #[serde(default)]
    pub client_token: String,
    #[serde(default)]
    pub yggdrasil_server: String,
    #[serde(default)]
    pub expiry_unix: i64,
}

impl Account {
    pub fn key(&self) -> String {
        if !self.uuid.is_empty() {
            self.uuid.clone()
        } else {
            format!("{}|{:?}", self.username, self.kind)
        }
    }

    pub fn uuid_tail(&self) -> String {
        let clean: String = self.uuid.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
        if clean.len() >= 4 {
            clean[clean.len() - 4..].to_string()
        } else {
            "0000".into()
        }
    }
}

pub fn create_offline_account(username: &str) -> Result<Account, String> {
    let name = username.trim();
    if name.is_empty() {
        return Err("请输入玩家名".into());
    }
    Ok(Account {
        username: name.to_string(),
        uuid: offline_uuid(name),
        kind: AccountKind::Offline,
        access_token: random_hex32(),
        refresh_token: String::new(),
        client_token: String::new(),
        yggdrasil_server: String::new(),
        expiry_unix: 0,
    })
}

fn random_hex32() -> String {
    let t = chrono::Utc::now().timestamp_nanos_opt().unwrap_or(1) as u128;
    let p = std::process::id() as u128;
    let mixed = t.wrapping_mul(6364136223846793005).wrapping_add(p << 64) ^ 0xA5A5_5A5A_1234_5678_9ABC_DEF0_FEDC_BA98;
    format!("{:032x}", mixed)
}

pub fn microsoft_authorize_url() -> String {
    format!(
        "https://login.live.com/oauth20_authorize.srf?client_id={}&response_type=code&redirect_uri={}&scope={}",
        MS_CLIENT_ID,
        MS_REDIRECT_URI,
        MS_SCOPE.replace(' ', "%20")
    )
}

/// Extracts `code=...` cleanly (respects query param boundaries, strips `#fragment`, percent-decodes).
pub fn extract_oauth_code(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("请粘贴浏览器登录完成后的跳转链接或授权码".into());
    }
    let no_frag = trimmed.split('#').next().unwrap_or(trimmed);
    let query = no_frag.split_once('?').map(|(_, q)| q).unwrap_or(no_frag);
    for pair in query.split('&') {
        if let Some(val) = pair.strip_prefix("code=") {
            let decoded = percent_decode(val.trim());
            if !decoded.is_empty() {
                return Ok(decoded);
            }
        }
    }
    if trimmed.starts_with("http") {
        return Err("链接中未找到 code= 参数，请确认已完成微软登录并复制了完整地址栏 URL".into());
    }
    Ok(trimmed.to_string())
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex_str) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex_str, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

/// Complete Microsoft OAuth2 -> Xbox Live -> XSTS -> Minecraft Services -> Profile pipeline (1:1 with `AuthenticationService.cs`).
pub async fn complete_microsoft_login(raw_code_or_url: &str) -> Result<Account, String> {
    let code = extract_oauth_code(raw_code_or_url)?;
    let client = build_http_client();

    // 1. Code -> Microsoft access_token + refresh_token
    let token_resp = client
        .post("https://login.live.com/oauth20_token.srf")
        .form(&[
            ("client_id", MS_CLIENT_ID),
            ("code", code.as_str()),
            ("grant_type", "authorization_code"),
            ("redirect_uri", MS_REDIRECT_URI),
            ("scope", MS_SCOPE),
        ])
        .send()
        .await
        .map_err(|e| format!("换取 Microsoft 令牌网络错误: {}", e))?;

    let token_status = token_resp.status();
    let token_body = token_resp.text().await.unwrap_or_default();
    if !token_status.is_success() {
        return Err(format!("换取 Microsoft 令牌失败 (HTTP {}): {}", token_status.as_u16(), trunc(&token_body, 260)));
    }
    let token_json: Value = serde_json::from_str(&token_body).map_err(|e| e.to_string())?;
    let ms_access = token_json.get("access_token").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let ms_refresh = token_json.get("refresh_token").and_then(|v| v.as_str()).unwrap_or("").to_string();
    if ms_access.is_empty() {
        return Err("Microsoft 未返回 access_token".into());
    }

    exchange_ms_token_to_minecraft(&client, &ms_access, &ms_refresh).await
}

pub async fn refresh_microsoft_account(acc: &Account) -> Result<Account, String> {
    if acc.kind != AccountKind::Microsoft || acc.refresh_token.is_empty() {
        return Err("该账号不支持微软令牌刷新".into());
    }
    let client = build_http_client();
    let resp = client
        .post("https://login.live.com/oauth20_token.srf")
        .form(&[
            ("client_id", MS_CLIENT_ID),
            ("refresh_token", acc.refresh_token.as_str()),
            ("grant_type", "refresh_token"),
            ("redirect_uri", MS_REDIRECT_URI),
            ("scope", MS_SCOPE),
        ])
        .send()
        .await
        .map_err(|e| format!("刷新令牌网络失败: {}", e))?;

    let st = resp.status();
    let body = resp.text().await.unwrap_or_default();
    if !st.is_success() {
        return Err(format!("刷新 Microsoft 令牌失败 (HTTP {}): {}", st.as_u16(), trunc(&body, 220)));
    }
    let j: Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    let ms_access = j.get("access_token").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let ms_refresh = j
        .get("refresh_token")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| acc.refresh_token.clone());

    exchange_ms_token_to_minecraft(&client, &ms_access, &ms_refresh).await
}

async fn exchange_ms_token_to_minecraft(
    client: &reqwest::Client,
    ms_access: &str,
    ms_refresh: &str,
) -> Result<Account, String> {
    // 2. Xbox Live authenticate
    let xbl_payload = json!({
        "Properties": {
            "AuthMethod": "RPS",
            "SiteName": "user.auth.xboxlive.com",
            "RpsTicket": format!("d={}", ms_access)
        },
        "RelyingParty": "http://auth.xboxlive.com",
        "TokenType": "JWT"
    });
    let xbl_resp = client
        .post("https://user.auth.xboxlive.com/user/authenticate")
        .json(&xbl_payload)
        .send()
        .await
        .map_err(|e| format!("Xbox Live 认证失败: {}", e))?;
    let xbl_st = xbl_resp.status();
    let xbl_body = xbl_resp.text().await.unwrap_or_default();
    if !xbl_st.is_success() {
        return Err(format!("Xbox Live 认证失败 (HTTP {}): {}", xbl_st.as_u16(), trunc(&xbl_body, 260)));
    }
    let xbl_json: Value = serde_json::from_str(&xbl_body).map_err(|e| e.to_string())?;
    let xbl_token = xbl_json
        .get("Token")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "Xbox Live 未返回 Token".to_string())?;

    // 3. XSTS authorize (with full Chinese XErr code diagnostics!)
    let xsts_payload = json!({
        "Properties": {
            "SandboxId": "RETAIL",
            "UserTokens": [xbl_token]
        },
        "RelyingParty": "rp://api.minecraftservices.com/",
        "TokenType": "JWT"
    });
    let xsts_resp = client
        .post("https://xsts.auth.xboxlive.com/xsts/authorize")
        .json(&xsts_payload)
        .send()
        .await
        .map_err(|e| format!("XSTS 授权失败: {}", e))?;
    let xsts_st = xsts_resp.status();
    let xsts_body = xsts_resp.text().await.unwrap_or_default();
    if !xsts_st.is_success() {
        let xerr = serde_json::from_str::<Value>(&xsts_body)
            .ok()
            .and_then(|v| v.get("XErr").and_then(|e| e.as_i64()))
            .unwrap_or(0);
        let hint = match xerr {
            2148916227 => "该账号已被 Xbox Live 封禁。",
            2148916233 => "该 Microsoft 账号还没有 Xbox 档案，请先到 xbox.com 登录创建。",
            2148916235 => "Xbox Live 在你所在的国家/地区不可用。",
            2148916236 | 2148916237 => "该账号需要完成成人验证（地区限制）。",
            2148916238 => "这是未成年账号，需要先由成年人添加到家庭组。",
            _ => "",
        };
        return Err(if hint.is_empty() {
            format!("XSTS 授权失败 (HTTP {}): {}", xsts_st.as_u16(), trunc(&xsts_body, 260))
        } else {
            format!("XSTS 授权失败: {}", hint)
        });
    }
    let xsts_json: Value = serde_json::from_str(&xsts_body).map_err(|e| e.to_string())?;
    let xsts_token = xsts_json.get("Token").and_then(|v| v.as_str()).ok_or("XSTS 缺少 Token")?;
    let uhs = xsts_json
        .get("DisplayClaims")
        .and_then(|d| d.get("xui"))
        .and_then(|x| x.as_array())
        .and_then(|a| a.first())
        .and_then(|o| o.get("uhs"))
        .and_then(|u| u.as_str())
        .ok_or("XSTS 缺少 UHS")?;

    // 4. Minecraft login_with_xbox
    let mc_payload = json!({
        "identityToken": format!("XBL3.0 x={};{}", uhs, xsts_token)
    });
    let mc_resp = client
        .post("https://api.minecraftservices.com/authentication/login_with_xbox")
        .json(&mc_payload)
        .send()
        .await
        .map_err(|e| format!("Minecraft 登录失败: {}", e))?;
    let mc_st = mc_resp.status();
    let mc_body = mc_resp.text().await.unwrap_or_default();
    if !mc_st.is_success() {
        return Err(format!("Minecraft 登录失败 (HTTP {}): {}", mc_st.as_u16(), trunc(&mc_body, 260)));
    }
    let mc_json: Value = serde_json::from_str(&mc_body).map_err(|e| e.to_string())?;
    let mc_token = mc_json
        .get("access_token")
        .and_then(|v| v.as_str())
        .ok_or("Minecraft 未返回 access_token")?
        .to_string();
    let expires_in = mc_json.get("expires_in").and_then(|v| v.as_i64()).unwrap_or(86400);

    // 5. Fetch Minecraft Java Profile
    let prof_resp = client
        .get("https://api.minecraftservices.com/minecraft/profile")
        .bearer_auth(&mc_token)
        .send()
        .await
        .map_err(|e| format!("获取游戏档案失败: {}", e))?;
    let prof_st = prof_resp.status();
    let prof_body = prof_resp.text().await.unwrap_or_default();
    if !prof_st.is_success() {
        if prof_st.as_u16() == 404 {
            return Err("该微软账号未购买 Minecraft: Java 版（或尚未创建角色名）".into());
        }
        return Err(format!("获取游戏档案失败 (HTTP {}): {}", prof_st.as_u16(), trunc(&prof_body, 220)));
    }
    let prof_json: Value = serde_json::from_str(&prof_body).map_err(|e| e.to_string())?;
    let name = prof_json.get("name").and_then(|v| v.as_str()).ok_or("档案缺少 name")?.to_string();
    let id = prof_json.get("id").and_then(|v| v.as_str()).ok_or("档案缺少 id")?.to_string();

    Ok(Account {
        username: name,
        uuid: id,
        kind: AccountKind::Microsoft,
        access_token: mc_token,
        refresh_token: ms_refresh.to_string(),
        client_token: String::new(),
        yggdrasil_server: String::new(),
        expiry_unix: chrono::Utc::now().timestamp() + expires_in,
    })
}

/// Complete Yggdrasil / LittleSkin / BlessingSkin external login (1:1 with `YggdrasilAuthService.cs`).
pub async fn login_yggdrasil(server: &str, username: &str, password: &str) -> Result<Account, String> {
    let mut url = server.trim().to_string();
    if url.is_empty() {
        return Err("请填写外置登录服务器地址（例如 https://littleskin.cn/api/yggdrasil）".into());
    }
    if !url.starts_with("http://") && !url.starts_with("https://") {
        url = format!("https://{}", url);
    }
    let url = url.trim_end_matches('/').to_string();
    if username.trim().is_empty() || password.is_empty() {
        return Err("请填写邮箱/用户名与密码".into());
    }

    let client = build_http_client();
    // 1. Validate API root returns valid Yggdrasil JSON metadata
    let root_resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("无法连接外置服务器: {}", e))?;
    if !root_resp.status().is_success() {
        return Err(format!("外置服务器返回 HTTP {}，请检查 API Root 地址", root_resp.status().as_u16()));
    }
    let root_txt = root_resp.text().await.unwrap_or_default();
    if serde_json::from_str::<Value>(&root_txt).is_err() {
        return Err("目标地址返回的不是有效的 Yggdrasil API JSON，请填写正确的 API Root（如 https://littleskin.cn/api/yggdrasil）".into());
    }

    // 2. Authenticate
    let client_token = random_hex32();
    let payload = json!({
        "username": username.trim(),
        "password": password,
        "clientToken": client_token,
        "requestUser": true
    });
    let auth_resp = client
        .post(format!("{}/authserver/authenticate", url))
        .json(&payload)
        .send()
        .await
        .map_err(|e| format!("外置登录请求失败: {}", e))?;
    let st = auth_resp.status();
    let body = auth_resp.text().await.unwrap_or_default();
    if !st.is_success() {
        let msg = serde_json::from_str::<Value>(&body)
            .ok()
            .and_then(|v| {
                v.get("errorMessage")
                    .or_else(|| v.get("error"))
                    .and_then(|s| s.as_str())
                    .map(|s| s.to_string())
            })
            .unwrap_or_else(|| format!("登录失败 (HTTP {})", st.as_u16()));
        return Err(msg);
    }

    let root: Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    let access_token = root.get("accessToken").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let profile = root
        .get("selectedProfile")
        .or_else(|| root.get("availableProfiles").and_then(|a| a.as_array()).and_then(|a| a.first()));
    let profile_id = profile.and_then(|p| p.get("id")).and_then(|v| v.as_str()).unwrap_or("").to_string();
    let profile_name = profile
        .and_then(|p| p.get("name"))
        .and_then(|v| v.as_str())
        .unwrap_or(username.trim())
        .to_string();

    if access_token.is_empty() || profile_id.is_empty() {
        return Err("外置账号尚未在皮肤站创建游戏角色，请先创建角色后再登录".into());
    }

    Ok(Account {
        username: profile_name,
        uuid: profile_id,
        kind: AccountKind::Yggdrasil,
        access_token,
        refresh_token: String::new(),
        client_token,
        yggdrasil_server: url,
        expiry_unix: chrono::Utc::now().timestamp() + 43200,
    })
}

/// Ensures `%APPDATA%\TsuruLauncher\runtime\authlib-injector.jar` exists for Yggdrasil launch.
pub async fn ensure_authlib_injector() -> Result<PathBuf, String> {
    let path = tsuru_appdata_dir().join("runtime").join("authlib-injector.jar");
    if let Ok(meta) = std::fs::metadata(&path) {
        if meta.len() > 200 * 1024 {
            return Ok(path);
        }
    }
    let client = build_http_client();
    let meta_json: Value = client
        .get(AUTHLIB_META_URL)
        .send()
        .await
        .map_err(|e| format!("获取 authlib-injector 元数据失败: {}", e))?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    let dl_url = meta_json
        .get("download_url")
        .and_then(|v| v.as_str())
        .ok_or("authlib-injector 元数据缺少 download_url")?;
    let bytes = client
        .get(dl_url)
        .send()
        .await
        .map_err(|e| format!("下载 authlib-injector 失败: {}", e))?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;
    if bytes.len() < 200 * 1024 {
        return Err(format!("下载的 authlib-injector.jar 异常过小 ({} 字节)，可能被代理或错误页拦截", bytes.len()));
    }
    if let Some(parent) = path.parent() {
        let _ = tokio::fs::create_dir_all(parent).await;
    }
    tokio::fs::write(&path, &bytes).await.map_err(|e| e.to_string())?;
    Ok(path)
}

/// Validates and refreshes a Yggdrasil token before game launch (1:1 with `YggdrasilAuthService.cs`).
pub async fn ensure_yggdrasil_valid(acc: &Account) -> Result<Option<Account>, String> {
    if acc.kind != AccountKind::Yggdrasil || acc.yggdrasil_server.is_empty() {
        return Ok(None);
    }
    if acc.access_token.is_empty() {
        return Err("外置账号令牌为空，请在账号栏重新登录".into());
    }
    let client = build_http_client();
    let base = acc.yggdrasil_server.trim_end_matches('/');
    let val_payload = json!({
        "accessToken": acc.access_token,
        "clientToken": acc.client_token,
    });
    if let Ok(resp) = client
        .post(format!("{}/authserver/validate", base))
        .json(&val_payload)
        .send()
        .await
    {
        if resp.status().as_u16() == 204 || resp.status().is_success() {
            return Ok(None);
        }
    }

    // Try refresh
    let ref_resp = client
        .post(format!("{}/authserver/refresh", base))
        .json(&val_payload)
        .send()
        .await
        .map_err(|e| format!("外置令牌刷新网络失败: {}", e))?;
    if !ref_resp.status().is_success() {
        return Err(format!("外置账号会话已过期 (HTTP {})，请重新登录外置账号", ref_resp.status().as_u16()));
    }
    let v: Value = ref_resp.json().await.map_err(|e| e.to_string())?;
    let new_token = v.get("accessToken").and_then(|s| s.as_str()).unwrap_or("").to_string();
    if new_token.is_empty() {
        return Err("外置服务器刷新未返回 accessToken".into());
    }
    let mut updated = acc.clone();
    updated.access_token = new_token;
    if let Some(ct) = v.get("clientToken").and_then(|s| s.as_str()) {
        updated.client_token = ct.to_string();
    }
    updated.expiry_unix = chrono::Utc::now().timestamp() + 43200;
    Ok(Some(updated))
}

fn trunc(s: &str, max: usize) -> String {
    if s.chars().count() <= max { s.to_string() } else { format!("{}…", s.chars().take(max).collect::<String>()) }
}
