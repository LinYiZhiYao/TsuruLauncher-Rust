use crate::core::config::tsuru_appdata_dir;
use crate::core::modrinth::{build_download_client, build_http_client};
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::VecDeque;
use std::fs;
use std::net::{Ipv4Addr, SocketAddrV4, TcpListener, UdpSocket};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{Emitter, WebviewWindow};

const DEFAULT_RELAY: &str = "tcp://public.easytier.top:11010";
const RPC_PORT: u16 = 15888;
const MC_LAN_MULTICAST: Ipv4Addr = Ipv4Addr::new(224, 0, 2, 60);
const MC_LAN_PORT: u16 = 4445;

#[derive(Debug, Clone, Serialize)]
pub struct P2pPeerInfo {
    pub hostname: String,
    pub ipv4: String,
    pub cost: String,       // "P2P 直连" | "中继 Relay" | "本机"
    pub latency_ms: f64,
    pub tunnel_proto: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct P2pStatusDto {
    pub installed: bool,
    pub core_version: String,
    pub running: bool,
    pub mode: String,             // "idle" | "host" | "guest"
    pub invite_code: String,
    pub local_connect_addr: String, // e.g. "127.0.0.1:25565" for Guest
    pub host_port: u16,
    pub relay_url: String,
    pub lan_broadcasting: bool,
    pub peers: Vec<P2pPeerInfo>,
    pub logs: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DetectedLanWorld {
    pub motd: String,
    pub port: u16,
}

#[derive(Debug, Clone, Serialize)]
pub struct RelayNodeProbe {
    pub url: String,
    pub label: String,
    pub region: String,
    pub proto: String,
    pub online: bool,
    pub latency_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct InvitePreviewDto {
    pub valid: bool,
    pub host_port: u16,
    pub relay_url: String,
    pub backup_relay: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct InvitePayload {
    n: String,  // network name
    s: String,  // network secret
    ip: String, // host LAN IPv4 exposed via `-n <ip>/32`
    p: u16,     // host Minecraft LAN port
    r: String,  // primary relay URL
    #[serde(default)]
    b: String,  // optional backup relay URL
}

pub struct P2pRuntime {
    pub child: Option<Child>,
    pub mode: String,
    pub invite_code: String,
    pub local_connect_addr: String,
    pub host_port: u16,
    pub relay_url: String,
    pub lan_stop: Option<Arc<AtomicBool>>,
    pub logs: Arc<Mutex<VecDeque<String>>>,
}

impl Default for P2pRuntime {
    fn default() -> Self {
        Self {
            child: None,
            mode: "idle".into(),
            invite_code: String::new(),
            local_connect_addr: String::new(),
            host_port: 25565,
            relay_url: DEFAULT_RELAY.into(),
            lan_stop: None,
            logs: Arc::new(Mutex::new(VecDeque::with_capacity(80))),
        }
    }
}

impl P2pRuntime {
    pub fn stop(&mut self) {
        if let Some(flag) = self.lan_stop.take() {
            flag.store(true, Ordering::Relaxed);
        }
        if let Some(mut ch) = self.child.take() {
            let _ = ch.kill();
            let _ = ch.wait();
        }
        self.mode = "idle".into();
        self.invite_code.clear();
        self.local_connect_addr.clear();
        push_log(&self.logs, "[Tsuru P2P] 联机隧道已停止并清理完毕。");
    }

    pub fn is_alive(&mut self) -> bool {
        if let Some(ch) = self.child.as_mut() {
            match ch.try_wait() {
                Ok(None) => true,
                _ => {
                    self.child = None;
                    if let Some(flag) = self.lan_stop.take() {
                        flag.store(true, Ordering::Relaxed);
                    }
                    self.mode = "idle".into();
                    false
                }
            }
        } else {
            false
        }
    }
}

fn push_log(buf: &Arc<Mutex<VecDeque<String>>>, msg: impl Into<String>) {
    if let Ok(mut g) = buf.lock() {
        while g.len() >= 80 {
            g.pop_front();
        }
        g.push_back(msg.into());
    }
}

pub fn easytier_dir() -> PathBuf {
    tsuru_appdata_dir().join("p2p").join("easytier")
}

pub fn easytier_core_path() -> PathBuf {
    easytier_dir().join("easytier-core.exe")
}

pub fn easytier_cli_path() -> PathBuf {
    easytier_dir().join("easytier-cli.exe")
}

pub fn is_easytier_installed() -> bool {
    easytier_core_path().is_file()
}

pub fn probe_easytier_version() -> String {
    let core = easytier_core_path();
    if !core.is_file() {
        return String::new();
    }
    let mut cmd = Command::new(&core);
    cmd.arg("--version");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    cmd.output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

#[derive(Debug, Clone, Serialize)]
struct P2pDlEvent {
    stage: String,
    percent: u8,
}

/// Downloads latest EasyTier Windows x64 release from GitHub (with CN mirror fallback) and extracts core + cli.
pub async fn download_easytier_core(window: &WebviewWindow) -> Result<String, String> {
    let emit = |stage: &str, percent: u8| {
        let _ = window.emit(
            "p2p-dl-progress",
            P2pDlEvent {
                stage: stage.to_string(),
                percent,
            },
        );
    };

    emit("正在查询 EasyTier 最新 Windows 核心...", 8);
    let client = build_http_client();
    let rel_url = "https://api.github.com/repos/EasyTier/EasyTier/releases/latest";
    let resp = client
        .get(rel_url)
        .send()
        .await
        .map_err(|e| format!("查询 EasyTier 版本失败: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!("GitHub API 返回 HTTP {}", resp.status().as_u16()));
    }
    let v: Value = resp.json().await.map_err(|e| e.to_string())?;
    let tag = v
        .get("tag_name")
        .and_then(|s| s.as_str())
        .unwrap_or("latest")
        .to_string();
    let asset_url = v
        .get("assets")
        .and_then(|a| a.as_array())
        .and_then(|arr| {
            arr.iter().find(|x| {
                x.get("name")
                    .and_then(|n| n.as_str())
                    .map(|n| {
                        let low = n.to_ascii_lowercase();
                        low.contains("windows") && low.contains("x86_64") && low.ends_with(".zip")
                    })
                    .unwrap_or(false)
            })
        })
        .and_then(|x| x.get("browser_download_url"))
        .and_then(|u| u.as_str())
        .ok_or_else(|| "未在 EasyTier Release 中找到 windows-x86_64.zip".to_string())?
        .to_string();

    let candidates = [
        asset_url.clone(),
        format!("https://gh-proxy.com/{}", asset_url),
        format!("https://mirror.ghproxy.com/{}", asset_url),
    ];

    let dl_client = build_download_client();
    let mut zip_bytes: Option<Vec<u8>> = None;
    let mut last_err = String::new();

    for (idx, url) in candidates.iter().enumerate() {
        emit(
            if idx == 0 {
                "正在下载 EasyTier 核心 (~8 MB)..."
            } else {
                "正在切换加速镜像下载 EasyTier 核心..."
            },
            20,
        );
        match dl_client.get(url).send().await {
            Ok(mut r) if r.status().is_success() => {
                let total = r.content_length().unwrap_or(0);
                let mut data = Vec::with_capacity(total.min(32 * 1024 * 1024) as usize);
                let mut ok = true;
                while let Ok(Some(chunk)) = r.chunk().await {
                    data.extend_from_slice(&chunk);
                    if total > 0 {
                        let p = (20.0 + (data.len() as f64 / total as f64) * 65.0).min(85.0) as u8;
                        emit("正在下载 EasyTier 联机核心...", p);
                    }
                    if data.len() > 64 * 1024 * 1024 {
                        ok = false;
                        break;
                    }
                }
                if ok && data.len() > 500_000 {
                    zip_bytes = Some(data);
                    break;
                }
            }
            Ok(r) => last_err = format!("HTTP {}", r.status().as_u16()),
            Err(e) => last_err = e.to_string(),
        }
    }

    let bytes = zip_bytes.ok_or_else(|| format!("下载 EasyTier 失败: {}", last_err))?;
    emit("正在解压 easytier-core.exe 与 easytier-cli.exe...", 90);

    let dest = easytier_dir();
    tokio::task::spawn_blocking(move || -> Result<(), String> {
        fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
        let cursor = std::io::Cursor::new(bytes);
        let mut archive = zip::ZipArchive::new(cursor).map_err(|e| format!("解压 ZIP 失败: {}", e))?;
        let mut found_core = false;
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
            if entry.is_dir() {
                continue;
            }
            let base = PathBuf::from(entry.name())
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            let low = base.to_ascii_lowercase();
            if low == "easytier-core.exe" || low == "easytier-cli.exe" || low == "packet.dll" || low == "wintun.dll" {
                let mut out = fs::File::create(dest.join(&base)).map_err(|e| e.to_string())?;
                std::io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
                if low == "easytier-core.exe" {
                    found_core = true;
                }
            }
        }
        if !found_core {
            return Err("压缩包内未找到 easytier-core.exe".into());
        }
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())??;

    emit("EasyTier 核心就绪", 100);
    Ok(tag)
}

/// Detects the machine's primary non-loopback LAN IPv4 address (zero external network traffic sent).
fn detect_local_lan_ip() -> String {
    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
        if sock.connect("223.5.5.5:80").is_ok() {
            if let Ok(std::net::SocketAddr::V4(addr)) = sock.local_addr() {
                let ip = addr.ip();
                if !ip.is_loopback() && !ip.is_unspecified() {
                    return ip.to_string();
                }
            }
        }
    }
    "127.0.0.1".into()
}

/// Listens briefly on Minecraft's LAN multicast `224.0.2.60:4445` to auto-discover an open LAN world's port.
pub fn scan_minecraft_lan_worlds(timeout_ms: u64) -> Vec<DetectedLanWorld> {
    let mut found: Vec<DetectedLanWorld> = Vec::new();
    let Ok(sock) = UdpSocket::bind(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, MC_LAN_PORT)) else {
        return found;
    };
    let _ = sock.join_multicast_v4(&MC_LAN_MULTICAST, &Ipv4Addr::UNSPECIFIED);
    let _ = sock.set_read_timeout(Some(Duration::from_millis(250)));

    let deadline = std::time::Instant::now() + Duration::from_millis(timeout_ms.clamp(600, 3500));
    let mut buf = [0u8; 1024];
    while std::time::Instant::now() < deadline {
        if let Ok((n, _)) = sock.recv_from(&mut buf) {
            let txt = String::from_utf8_lossy(&buf[..n]);
            if let Some(port) = extract_tag(&txt, "[AD]", "[/AD]").and_then(|s| s.trim().parse::<u16>().ok()) {
                if !found.iter().any(|w| w.port == port) {
                    let motd = extract_tag(&txt, "[MOTD]", "[/MOTD]")
                        .unwrap_or("局域网世界")
                        .to_string();
                    found.push(DetectedLanWorld { motd, port });
                }
            }
        }
    }
    found
}

fn extract_tag<'a>(s: &'a str, open: &str, close: &str) -> Option<&'a str> {
    let a = s.find(open)? + open.len();
    let b = s[a..].find(close)? + a;
    Some(&s[a..b])
}

fn pick_free_local_port(preferred: u16) -> u16 {
    if TcpListener::bind(("127.0.0.1", preferred)).is_ok() {
        return preferred;
    }
    if let Ok(l) = TcpListener::bind(("127.0.0.1", 0)) {
        if let Ok(a) = l.local_addr() {
            return a.port();
        }
    }
    25566
}

fn random_token(len: usize) -> String {
    const ALPHA: &[u8] = b"abcdefghjkmnpqrstuvwxyz23456789";
    let mut seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x5eed1234)
        ^ (std::process::id() as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let mut out = String::with_capacity(len);
    for _ in 0..len {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        out.push(ALPHA[(seed as usize) % ALPHA.len()] as char);
    }
    out
}

fn encode_invite(payload: &InvitePayload) -> Result<String, String> {
    let json = serde_json::to_string(payload).map_err(|e| e.to_string())?;
    let b64 = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(json.as_bytes());
    Ok(format!("TSURU-{}", b64))
}

fn decode_invite(code: &str) -> Result<InvitePayload, String> {
    let clean = code.trim();
    let body = clean
        .strip_prefix("TSURU-")
        .or_else(|| clean.strip_prefix("tsuru-"))
        .ok_or_else(|| "邀请码格式无效（应以 TSURU- 开头）".to_string())?;
    let raw = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(body)
        .map_err(|_| "邀请码 Base64 解码失败，请确认复制完整".to_string())?;
    serde_json::from_slice::<InvitePayload>(&raw)
        .map_err(|_| "邀请码内容已损坏或版本不匹配".to_string())
}

fn spawn_easytier_logged(
    args: &[String],
    logs: &Arc<Mutex<VecDeque<String>>>,
) -> Result<Child, String> {
    let core = easytier_core_path();
    if !core.is_file() {
        return Err("尚未安装 EasyTier 联机核心，请先点击「一键下载联机核心」".into());
    }
    let mut cmd = Command::new(&core);
    cmd.args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("启动 easytier-core 失败: {}", e))?;

    if let Some(out) = child.stdout.take() {
        let lb = Arc::clone(logs);
        std::thread::spawn(move || {
            use std::io::{BufRead, BufReader};
            let reader = BufReader::new(out);
            for line in reader.lines().flatten() {
                if !line.trim().is_empty() {
                    push_log(&lb, line);
                }
            }
        });
    }
    if let Some(err) = child.stderr.take() {
        let lb = Arc::clone(logs);
        std::thread::spawn(move || {
            use std::io::{BufRead, BufReader};
            let reader = BufReader::new(err);
            for line in reader.lines().flatten() {
                if !line.trim().is_empty() {
                    push_log(&lb, line);
                }
            }
        });
    }
    Ok(child)
}

pub fn preview_invite_code(code: &str) -> InvitePreviewDto {
    match decode_invite(code) {
        Ok(inv) => InvitePreviewDto {
            valid: true,
            host_port: inv.p,
            relay_url: inv.r,
            backup_relay: inv.b,
            error: None,
        },
        Err(e) => InvitePreviewDto {
            valid: false,
            host_port: 0,
            relay_url: String::new(),
            backup_relay: String::new(),
            error: Some(e),
        },
    }
}

fn parse_relay_host_port(url: &str) -> Option<(String, String, u16)> {
    let trimmed = url.trim();
    let (proto, rest) = trimmed.split_once("://")?;
    let host_port = rest.split('/').next().unwrap_or(rest);
    if let Some((h, p)) = host_port.rsplit_once(':') {
        if let Ok(port) = p.parse::<u16>() {
            return Some((proto.to_ascii_lowercase(), h.to_string(), port));
        }
    }
    let default_port = match proto.to_ascii_lowercase().as_str() {
        "wss" | "https" => 443,
        "ws" | "http" => 11011,
        _ => 11010,
    };
    Some((proto.to_ascii_lowercase(), host_port.to_string(), default_port))
}

/// Fetches community EasyTier public relays (best-effort) + built-in multi-protocol CN/Global relays,
/// then benchmarks TCP handshake RTT concurrently across all candidates!
pub async fn benchmark_public_relays() -> Vec<RelayNodeProbe> {
    let mut candidates: Vec<(String, String, String)> = vec![
        ("tcp://public.easytier.top:11010".into(), "EasyTier 官方主节点".into(), "默认 · TCP".into()),
        ("tcp://public.easytier.cn:11010".into(), "EasyTier 国内官方".into(), "国内 · TCP".into()),
        ("wss://public.easytier.top:11012".into(), "EasyTier WSS 穿透".into(), "防封端口 · WSS".into()),
        ("ws://public.easytier.top:11011".into(), "EasyTier WS 节点".into(), "默认 · WS".into()),
        ("tcp://public2.easytier.cn:11010".into(), "EasyTier 国内二线".into(), "国内 · TCP".into()),
        ("tcp://ah.nkbpal.cn:11010".into(), "社区公益 · 安徽节点".into(), "华东 · TCP".into()),
        ("tcp://public.easytier.net:11010".into(), "EasyTier 国际线路".into(), "海外 · TCP".into()),
        ("tcp://et.ie12ty.com:11010".into(), "社区公益 · ie12ty".into(), "国内 · TCP".into()),
    ];

    // Best-effort live pull from community uptime API (fast 3s cap so offline/blocked never stalls)
    let fast_http = reqwest::Client::builder()
        .user_agent("TsuruLauncher/1.2.0")
        .connect_timeout(Duration::from_secs(2))
        .timeout(Duration::from_secs(3))
        .build();
    if let Ok(cli) = fast_http {
        if let Ok(resp) = cli
            .get("https://uptime.easytier.cn/api/nodes?page=1&per_page=15")
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(v) = resp.json::<Value>().await {
                    let arr = v
                        .get("data")
                        .and_then(|d| d.get("items").or(Some(d)))
                        .and_then(|x| x.as_array());
                    if let Some(items) = arr {
                        for it in items.iter().take(12) {
                            let is_active = it.get("is_active").and_then(|b| b.as_bool()).unwrap_or(true);
                            if !is_active {
                                continue;
                            }
                            let host = it
                                .get("address")
                                .or_else(|| it.get("host"))
                                .and_then(|s| s.as_str())
                                .unwrap_or("")
                                .trim();
                            if host.is_empty() {
                                continue;
                            }
                            let url = if host.contains("://") {
                                host.to_string()
                            } else {
                                format!("tcp://{}", host)
                            };
                            if !candidates.iter().any(|(u, _, _)| u.eq_ignore_ascii_case(&url)) {
                                let name = it
                                    .get("name")
                                    .and_then(|s| s.as_str())
                                    .unwrap_or("社区实时节点")
                                    .to_string();
                                let tag = it
                                    .get("region")
                                    .or_else(|| it.get("location"))
                                    .and_then(|s| s.as_str())
                                    .unwrap_or("社区公益")
                                    .to_string();
                                candidates.push((url, name, tag));
                            }
                        }
                    }
                }
            }
        }
    }

    let mut set = tokio::task::JoinSet::new();
    for (url, label, region) in candidates.into_iter().take(16) {
        set.spawn(async move {
            let Some((proto, host, port)) = parse_relay_host_port(&url) else {
                return RelayNodeProbe {
                    url,
                    label,
                    region,
                    proto: "tcp".into(),
                    online: false,
                    latency_ms: 0,
                };
            };
            let target = format!("{}:{}", host, port);
            let start = std::time::Instant::now();
            let ok = matches!(
                tokio::time::timeout(
                    Duration::from_millis(2200),
                    tokio::net::TcpStream::connect(&target)
                )
                .await,
                Ok(Ok(_))
            );
            let latency_ms = if ok {
                start.elapsed().as_millis().max(1) as u64
            } else {
                0
            };
            RelayNodeProbe {
                url,
                label,
                region,
                proto: proto.to_ascii_uppercase(),
                online: ok,
                latency_ms,
            }
        });
    }

    let mut out = Vec::new();
    while let Some(res) = set.join_next().await {
        if let Ok(item) = res {
            out.push(item);
        }
    }
    out.sort_by(|a, b| {
        b.online
            .cmp(&a.online)
            .then_with(|| {
                let la = if a.online { a.latency_ms } else { u64::MAX };
                let lb = if b.online { b.latency_ms } else { u64::MAX };
                la.cmp(&lb)
            })
            .then_with(|| a.label.cmp(&b.label))
    });
    out
}

/// Starts Host P2P Room in zero-UAC `--no-tun` subnet-proxy mode (`-n <lan_ip>/32`) with optional dual-relay failover!
pub fn start_host_room(
    rt: &mut P2pRuntime,
    host_port: u16,
    relay_url: &str,
    backup_relay_url: &str,
) -> Result<String, String> {
    rt.stop();
    let relay = if relay_url.trim().is_empty() {
        DEFAULT_RELAY.to_string()
    } else {
        relay_url.trim().to_string()
    };
    let backup = backup_relay_url.trim().to_string();
    let lan_ip = detect_local_lan_ip();
    let net_name = format!("tsuru-{}", random_token(8));
    let net_secret = random_token(10);

    let mut args = vec![
        "--no-tun".to_string(),
        "--ipv4".to_string(),
        "10.144.144.1".to_string(),
        "--hostname".to_string(),
        "TsuruHost".to_string(),
        "--network-name".to_string(),
        net_name.clone(),
        "--network-secret".to_string(),
        net_secret.clone(),
        "-p".to_string(),
        relay.clone(),
    ];
    if !backup.is_empty() && !backup.eq_ignore_ascii_case(&relay) {
        args.push("-p".to_string());
        args.push(backup.clone());
    }
    args.extend([
        "-n".to_string(),
        format!("{}/32", lan_ip),
        "--rpc-portal".to_string(),
        format!("127.0.0.1:{}", RPC_PORT),
    ]);

    push_log(
        &rt.logs,
        format!(
            "[Tsuru P2P] 启动房主房间（免管理员 --no-tun）暴露 {}:{}，主中继 {}{}",
            lan_ip,
            host_port,
            relay,
            if !backup.is_empty() { format!("，备用 {}", backup) } else { String::new() }
        ),
    );
    let child = spawn_easytier_logged(&args, &rt.logs)?;
    let invite = encode_invite(&InvitePayload {
        n: net_name,
        s: net_secret,
        ip: lan_ip,
        p: host_port,
        r: relay.clone(),
        b: backup,
    })?;

    rt.child = Some(child);
    rt.mode = "host".into();
    rt.invite_code = invite.clone();
    rt.local_connect_addr = format!("127.0.0.1:{}", host_port);
    rt.host_port = host_port;
    rt.relay_url = relay;
    Ok(invite)
}

/// Joins a Host's P2P room using zero-UAC `--no-tun` + `--port-forward` AND broadcasts it to local Minecraft LAN list!
pub fn start_guest_room(
    rt: &mut P2pRuntime,
    invite_code: &str,
    preferred_local_port: u16,
) -> Result<String, String> {
    rt.stop();
    let inv = decode_invite(invite_code)?;
    let local_port = pick_free_local_port(if preferred_local_port == 0 {
        25565
    } else {
        preferred_local_port
    });
    let bind_addr = format!("127.0.0.1:{}", local_port);
    let forward_rule = format!("tcp://{}/{}:{}", bind_addr, inv.ip, inv.p);

    let mut args = vec![
        "--no-tun".to_string(),
        "-d".to_string(),
        "--hostname".to_string(),
        format!("TsuruGuest-{}", random_token(4)),
        "--network-name".to_string(),
        inv.n,
        "--network-secret".to_string(),
        inv.s,
        "-p".to_string(),
        inv.r.clone(),
    ];
    if !inv.b.trim().is_empty() && !inv.b.eq_ignore_ascii_case(&inv.r) {
        args.push("-p".to_string());
        args.push(inv.b.clone());
    }
    args.extend([
        "--port-forward".to_string(),
        forward_rule.clone(),
        "--rpc-portal".to_string(),
        format!("127.0.0.1:{}", RPC_PORT),
    ]);

    push_log(
        &rt.logs,
        format!(
            "[Tsuru P2P] 加入好友房间（免管理员端口转发 {}），中继 {}",
            forward_rule, inv.r
        ),
    );
    let child = spawn_easytier_logged(&args, &rt.logs)?;

    // Spawn local Minecraft LAN UDP broadcaster (`224.0.2.60:4445`) so the room auto-appears in Multiplayer!
    let stop_flag = Arc::new(AtomicBool::new(false));
    let sf = Arc::clone(&stop_flag);
    std::thread::spawn(move || {
        if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
            let msg = format!("[MOTD]§a[Tsuru P2P] 好友联机房间 ({})[/MOTD][AD]{}[/AD]", local_port, local_port);
            let target = SocketAddrV4::new(MC_LAN_MULTICAST, MC_LAN_PORT);
            while !sf.load(Ordering::Relaxed) {
                let _ = sock.send_to(msg.as_bytes(), target);
                std::thread::sleep(Duration::from_millis(1500));
            }
        }
    });

    rt.child = Some(child);
    rt.mode = "guest".into();
    rt.invite_code = invite_code.trim().to_string();
    rt.local_connect_addr = bind_addr.clone();
    rt.host_port = inv.p;
    rt.relay_url = inv.r;
    rt.lan_stop = Some(stop_flag);
    Ok(bind_addr)
}

/// Queries live EasyTier peers via `easytier-cli.exe -p 127.0.0.1:15888 -o json peer`.
pub fn query_easytier_peers() -> Vec<P2pPeerInfo> {
    let cli = easytier_cli_path();
    if !cli.is_file() {
        return Vec::new();
    }
    let mut cmd = Command::new(&cli);
    cmd.args(["-p", &format!("127.0.0.1:{}", RPC_PORT), "-o", "json", "peer"]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let Ok(out) = cmd.output() else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    let Ok(arr) = serde_json::from_slice::<Vec<Value>>(&out.stdout) else {
        return Vec::new();
    };
    let mut peers = Vec::new();
    for item in arr {
        let hostname = item
            .get("hostname")
            .and_then(|s| s.as_str())
            .unwrap_or("节点")
            .to_string();
        let ipv4 = item
            .get("ipv4")
            .and_then(|s| s.as_str())
            .unwrap_or("")
            .to_string();
        let raw_cost = item
            .get("cost")
            .and_then(|s| s.as_str())
            .unwrap_or("");
        let cost = match raw_cost.to_ascii_lowercase().as_str() {
            "local" => "本机".into(),
            "p2p" => "P2P 直连".into(),
            "" => "连接中".into(),
            _ => "中继 Relay".into(),
        };
        let latency_ms = item
            .get("lat_ms")
            .and_then(|v| {
                v.as_f64()
                    .or_else(|| v.as_str().and_then(|s| s.trim().parse::<f64>().ok()))
            })
            .unwrap_or(0.0);
        let tunnel_proto = item
            .get("tunnel_proto")
            .and_then(|s| s.as_str())
            .unwrap_or("-")
            .to_string();
        peers.push(P2pPeerInfo {
            hostname,
            ipv4,
            cost,
            latency_ms,
            tunnel_proto,
        });
    }
    peers
}

pub fn build_status_dto(rt: &mut P2pRuntime, query_peers: bool) -> P2pStatusDto {
    let running = rt.is_alive();
    let installed = is_easytier_installed();
    let core_version = if installed {
        probe_easytier_version()
    } else {
        String::new()
    };
    let peers = if running && query_peers {
        query_easytier_peers()
    } else {
        Vec::new()
    };
    let logs = rt
        .logs
        .lock()
        .map(|g| g.iter().cloned().collect())
        .unwrap_or_default();
    P2pStatusDto {
        installed,
        core_version,
        running,
        mode: rt.mode.clone(),
        invite_code: rt.invite_code.clone(),
        local_connect_addr: rt.local_connect_addr.clone(),
        host_port: rt.host_port,
        relay_url: rt.relay_url.clone(),
        lan_broadcasting: rt.lan_stop.is_some(),
        peers,
        logs,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invite_encode_decode_with_backup_relay() {
        let payload = InvitePayload {
            n: "tsuru-1234".into(),
            s: "secretkey".into(),
            ip: "10.144.8.1".into(),
            p: 25565,
            r: "tcp://public.easytier.top:11010".into(),
            b: "wss://public.easytier.top:11012".into(),
        };
        let code = encode_invite(&payload).unwrap();
        assert!(code.starts_with("TSURU-"));
        let dec = decode_invite(&code).unwrap();
        assert_eq!(dec.n, "tsuru-1234");
        assert_eq!(dec.p, 25565);
        assert_eq!(dec.b, "wss://public.easytier.top:11012");

        let preview = preview_invite_code(&code);
        assert!(preview.valid);
        assert_eq!(preview.host_port, 25565);
        assert_eq!(preview.backup_relay, "wss://public.easytier.top:11012");
    }

    #[test]
    fn preview_rejects_bad_invite() {
        let bad = preview_invite_code("INVALID-1234");
        assert!(!bad.valid);
        assert!(bad.error.is_some());
    }
}
