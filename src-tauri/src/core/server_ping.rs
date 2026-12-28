use crate::core::nbt;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedServer {
    pub name: String,
    pub address: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ServerStatus {
    pub address: String,
    pub online: bool,
    pub latency_ms: u64,
    pub players_online: i64,
    pub players_max: i64,
    pub version_name: String,
    pub motd: String,
    pub favicon_data_url: Option<String>,
    pub player_sample: Vec<String>,
    pub error: Option<String>,
}

/// Pure Rust async Minecraft Server List Ping (SLP 1.7+ varint framed TCP protocol).
pub async fn ping_server(raw_address: &str) -> ServerStatus {
    let trimmed = raw_address.trim();
    if trimmed.is_empty() {
        return ServerStatus {
            address: String::new(),
            online: false,
            latency_ms: 0,
            players_online: 0,
            players_max: 0,
            version_name: String::new(),
            motd: String::new(),
            favicon_data_url: None,
            player_sample: Vec::new(),
            error: Some("请输入服务器地址".into()),
        };
    }

    let (host, port) = parse_host_port(trimmed);
    let addr = if host.contains(':') && !host.starts_with('[') {
        format!("[{}]:{}", host, port)
    } else {
        format!("{}:{}", host, port)
    };

    match tokio::time::timeout(Duration::from_secs(4), do_slp(&host, port, &addr, trimmed)).await {
        Ok(Ok(status)) => status,
        Ok(Err(e)) => ServerStatus {
            address: trimmed.to_string(),
            online: false,
            latency_ms: 0,
            players_online: 0,
            players_max: 0,
            version_name: String::new(),
            motd: String::new(),
            favicon_data_url: None,
            player_sample: Vec::new(),
            error: Some(e),
        },
        Err(_) => ServerStatus {
            address: trimmed.to_string(),
            online: false,
            latency_ms: 0,
            players_online: 0,
            players_max: 0,
            version_name: String::new(),
            motd: String::new(),
            favicon_data_url: None,
            player_sample: Vec::new(),
            error: Some("连接超时 (4s)".into()),
        },
    }
}

/// Concurrently pings multiple servers in parallel via tokio JoinSet (preserves input order).
pub async fn ping_servers_batch(addresses: Vec<String>) -> Vec<ServerStatus> {
    let mut set = tokio::task::JoinSet::new();
    let total = addresses.len();
    for (idx, addr) in addresses.into_iter().take(24).enumerate() {
        set.spawn(async move { (idx, ping_server(&addr).await) });
    }
    let mut slots: Vec<Option<ServerStatus>> = vec![None; total.min(24)];
    while let Some(res) = set.join_next().await {
        if let Ok((idx, st)) = res {
            if idx < slots.len() {
                slots[idx] = Some(st);
            }
        }
    }
    slots.into_iter().flatten().collect()
}

/// Reads Minecraft's `servers.dat` (NBT) to import all in-game multiplayer servers in one click.
pub fn import_servers_dat(game_dir: &Path) -> Result<Vec<SavedServer>, String> {
    let dat_path = game_dir.join("servers.dat");
    if !dat_path.is_file() {
        return Err(format!("未找到 {}，请先在 Minecraft 多人游戏里添加过服务器", dat_path.display()));
    }
    let (_, _, root) = nbt::parse_nbt_file(&dat_path)?;
    let Some(list) = root.get("servers").and_then(|t| t.as_list()) else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for item in list {
        let addr = item.get("ip").and_then(|t| t.as_str()).unwrap_or("").trim().to_string();
        if addr.is_empty() {
            continue;
        }
        let name = item
            .get("name")
            .and_then(|t| t.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| addr.clone());
        out.push(SavedServer { name, address: addr });
    }
    Ok(out)
}

async fn do_slp(host: &str, port: u16, addr: &str, orig: &str) -> Result<ServerStatus, String> {
    let start = Instant::now();
    let mut stream = TcpStream::connect(addr)
        .await
        .map_err(|e| format!("无法连接 {}: {}", addr, e))?;

    // Handshake packet (Packet ID 0x00)
    let mut payload = Vec::new();
    write_varint(&mut payload, 0x00);
    write_varint(&mut payload, 767); // 1.21 protocol
    write_varint(&mut payload, host.len() as i32);
    payload.extend_from_slice(host.as_bytes());
    payload.extend_from_slice(&port.to_be_bytes());
    write_varint(&mut payload, 1); // next state = status

    let mut frame = Vec::new();
    write_varint(&mut frame, payload.len() as i32);
    frame.extend_from_slice(&payload);

    // Status Request packet (length=1, packet_id=0x00)
    frame.push(0x01);
    frame.push(0x00);

    stream.write_all(&frame).await.map_err(|e| e.to_string())?;

    let _packet_len = read_varint(&mut stream).await?;
    let packet_id = read_varint(&mut stream).await?;
    if packet_id != 0x00 {
        return Err(format!("意外的数据包 ID: {}", packet_id));
    }
    let json_len = read_varint(&mut stream).await?;
    if json_len <= 0 || json_len > 262_144 {
        return Err("服务器响应异常".into());
    }
    let mut buf = vec![0u8; json_len as usize];
    stream.read_exact(&mut buf).await.map_err(|e| e.to_string())?;
    let latency_ms = start.elapsed().as_millis() as u64;

    let v: Value = serde_json::from_slice(&buf).map_err(|e| format!("JSON 解析失败: {}", e))?;
    let players_online = v.get("players").and_then(|p| p.get("online")).and_then(|x| x.as_i64()).unwrap_or(0);
    let players_max = v.get("players").and_then(|p| p.get("max")).and_then(|x| x.as_i64()).unwrap_or(0);
    let version_name = v
        .get("version")
        .and_then(|ver| ver.get("name"))
        .and_then(|x| x.as_str())
        .unwrap_or("Minecraft")
        .to_string();
    let motd = flatten_motd(v.get("description"));
    let favicon_data_url = v
        .get("favicon")
        .and_then(|x| x.as_str())
        .and_then(|s| {
            let clean = s.replace(['\r', '\n', ' '], "");
            let b64 = clean.strip_prefix("data:image/png;base64,")?;
            if b64.is_empty() || b64.len() > 262_144 {
                return None;
            }
            if b64.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/' || b == b'=') {
                Some(clean)
            } else {
                None
            }
        });
    let player_sample = v
        .get("players")
        .and_then(|p| p.get("sample"))
        .and_then(|a| a.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|p| p.get("name").and_then(|s| s.as_str()).map(|s| s.to_string()))
                .take(8)
                .collect()
        })
        .unwrap_or_default();

    Ok(ServerStatus {
        address: orig.to_string(),
        online: true,
        latency_ms,
        players_online,
        players_max,
        version_name,
        motd,
        favicon_data_url,
        player_sample,
        error: None,
    })
}

fn parse_host_port(raw: &str) -> (String, u16) {
    let s = raw.trim();
    if let Some(rest) = s.strip_prefix('[') {
        if let Some((h, tail)) = rest.split_once(']') {
            if let Some(port_str) = tail.strip_prefix(':') {
                if let Ok(port) = port_str.parse::<u16>() {
                    return (h.to_string(), port);
                }
            }
            return (h.to_string(), 25565);
        }
    }
    // Bare IPv6 address has multiple colons without brackets
    if s.matches(':').count() > 1 {
        return (s.to_string(), 25565);
    }
    if let Some((h, p)) = s.rsplit_once(':') {
        if let Ok(port) = p.parse::<u16>() {
            return (h.to_string(), port);
        }
    }
    (s.to_string(), 25565)
}

fn write_varint(buf: &mut Vec<u8>, mut val: i32) {
    let mut u = val as u32;
    loop {
        if (u & !0x7F) == 0 {
            buf.push(u as u8);
            return;
        }
        buf.push(((u & 0x7F) | 0x80) as u8);
        u >>= 7;
        val = u as i32;
        let _ = val;
    }
}

async fn read_varint(stream: &mut TcpStream) -> Result<i32, String> {
    let mut num_read = 0;
    let mut result: i32 = 0;
    loop {
        if num_read >= 5 {
            return Err("VarInt 溢出".into());
        }
        let mut b = [0u8; 1];
        stream.read_exact(&mut b).await.map_err(|e| e.to_string())?;
        let byte = b[0];
        result |= ((byte & 0x7F) as i32) << (7 * num_read);
        num_read += 1;
        if (byte & 0x80) == 0 {
            break;
        }
    }
    Ok(result)
}

fn flatten_motd(val: Option<&Value>) -> String {
    let Some(v) = val else { return String::new() };
    let mut out = String::new();
    collect_text(v, &mut out);
    // Strip Minecraft § formatting codes
    let mut clean = String::with_capacity(out.len());
    let mut chars = out.chars();
    while let Some(c) = chars.next() {
        if c == '§' {
            let _ = chars.next();
            continue;
        }
        if c == '\n' || c == '\r' {
            clean.push(' ');
        } else {
            clean.push(c);
        }
    }
    clean.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn collect_text(v: &Value, out: &mut String) {
    match v {
        Value::String(s) => out.push_str(s),
        Value::Object(map) => {
            if let Some(Value::String(t)) = map.get("text") {
                out.push_str(t);
            }
            if let Some(Value::Array(extra)) = map.get("extra") {
                for item in extra {
                    collect_text(item, out);
                }
            }
        }
        Value::Array(arr) => {
            for item in arr {
                collect_text(item, out);
            }
        }
        _ => {}
    }
}
