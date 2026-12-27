use crate::core::modrinth::build_http_client;
use crate::core::win_dialog;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[allow(dead_code)]
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct AiToolInfo {
    pub key: String,
    pub name: String,
    pub description: String,
    pub package: String,
    pub is_npm: bool,
    pub cmd_name: String,
    pub launch_args: String,
    pub installed: bool,
    pub version: String,
    pub latest_version: String,
    pub entry_path: String,
    pub checked_remote: bool,
}

impl AiToolInfo {
    pub fn has_update(&self) -> bool {
        self.installed
            && !self.latest_version.is_empty()
            && !self.version.is_empty()
            && self.latest_version != self.version
    }

    pub fn status_line(&self) -> String {
        if !self.installed {
            return "未安装".into();
        }
        let ver = if self.version.is_empty() { "?" } else { &self.version };
        if !self.checked_remote {
            return format!("已安装 · v{}（点「检测全部」查询最新版）", ver);
        }
        if self.has_update() {
            format!("已安装 · v{} -> 可更新至 v{}", ver, self.latest_version)
        } else if !self.latest_version.is_empty() {
            format!("已安装 · v{} · 已是最新", ver)
        } else {
            format!("已安装 · v{}", ver)
        }
    }
}

fn npm_root() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("npm")
}

fn read_pkg_json(pkg_json: &Path) -> Option<Value> {
    fs::read_to_string(pkg_json)
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
}

fn read_pkg_version(pkg_json: &Path) -> String {
    read_pkg_json(pkg_json)
        .and_then(|v| v.get("version").and_then(|x| x.as_str()).map(|x| x.to_string()))
        .unwrap_or_default()
}

/// Reads the real `bin` entry from `package.json` (1:1 with WPF `AiToolService.ReadBinEntry`).
fn read_bin_entry(pkg_dir: &Path) -> Option<PathBuf> {
    let v = read_pkg_json(&pkg_dir.join("package.json"))?;
    let rel = match v.get("bin") {
        Some(Value::String(s)) => Some(s.as_str()),
        Some(Value::Object(map)) => map
            .get("dsh")
            .and_then(|x| x.as_str())
            .or_else(|| map.values().next().and_then(|x| x.as_str())),
        _ => None,
    }?;
    let full = pkg_dir.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
    if full.is_file() { Some(full) } else { None }
}

fn find_dsh_dir() -> Option<(PathBuf, String)> {
    let home = dirs::home_dir()?;
    let profiles = home.join(".dsh").join("profiles");
    let mut candidates = vec![
        profiles.join("node_modules").join("@deepseek-ai").join("dsh"),
        npm_root().join("node_modules").join("@deepseek-ai").join("dsh"),
    ];
    if let Ok(rd) = fs::read_dir(&profiles) {
        for e in rd.flatten() {
            if e.path().is_dir() {
                candidates.push(e.path().join("node_modules").join("@deepseek-ai").join("dsh"));
            }
        }
    }
    let mut best: Option<(PathBuf, String)> = None;
    for dir in candidates {
        if dir.is_dir() {
            let ver = read_pkg_version(&dir.join("package.json"));
            if best.as_ref().map(|(_, bv)| ver > *bv).unwrap_or(true) {
                best = Some((dir, ver));
            }
        }
    }
    best
}

pub fn probe_local_ai_tools() -> Vec<AiToolInfo> {
    let npm = npm_root();
    let specs = [
        ("openclaw", "OpenClaw", "常驻网关服务 (:18789)", "openclaw", true, "openclaw.cmd", "gateway --port 18789"),
        ("claude", "Claude Code", "命令行 AI 编程助手", "@anthropic-ai/claude-code", true, "claude.cmd", ""),
        ("dsh", "DeepSeek Harness", "Web 界面 (dsh web)", "@deepseek-ai/dsh", false, "", "web"),
    ];

    specs
        .into_iter()
        .map(|(key, name, desc, pkg, is_npm, cmd_name, launch_args)| {
            let (installed, version, entry_path) = if is_npm {
                let entry = npm.join(cmd_name);
                let pkg_dir = npm.join("node_modules").join(pkg.replace('/', std::path::MAIN_SEPARATOR_STR));
                let ver = read_pkg_version(&pkg_dir.join("package.json"));
                (entry.is_file(), ver, entry.to_string_lossy().to_string())
            } else if let Some((dir, ver)) = find_dsh_dir() {
                let bin_js = read_bin_entry(&dir).unwrap_or_else(|| dir.join("lib").join("bin.js"));
                (bin_js.is_file(), ver, bin_js.to_string_lossy().to_string())
            } else {
                (false, String::new(), String::new())
            };

            AiToolInfo {
                key: key.into(),
                name: name.into(),
                description: desc.into(),
                package: pkg.into(),
                is_npm,
                cmd_name: cmd_name.into(),
                launch_args: launch_args.into(),
                installed,
                version,
                latest_version: String::new(),
                entry_path,
                checked_remote: false,
            }
        })
        .collect()
}

pub async fn check_ai_tools_updates() -> Vec<AiToolInfo> {
    let mut tools = probe_local_ai_tools();
    let client = build_http_client();
    for t in &mut tools {
        let url = format!("https://registry.npmjs.org/{}/latest", t.package);
        if let Ok(resp) = client.get(&url).send().await {
            if resp.status().is_success() {
                if let Ok(v) = resp.json::<Value>().await {
                    if let Some(ver) = v.get("version").and_then(|s| s.as_str()) {
                        t.latest_version = ver.to_string();
                    }
                }
            }
        }
        t.checked_remote = true;
    }
    tools
}

pub fn launch_ai_tool(tool: &AiToolInfo) -> Result<String, String> {
    if !tool.installed {
        return Err(format!("{} 尚未安装", tool.name));
    }
    let command_line = if tool.is_npm {
        if tool.launch_args.is_empty() {
            format!("\"{}\"", tool.entry_path)
        } else {
            format!("\"{}\" {}", tool.entry_path, tool.launch_args)
        }
    } else {
        format!("node \"{}\" {}", tool.entry_path, tool.launch_args)
    };
    Command::new("cmd")
        .args(["/C", "start", "", "cmd", "/K", &command_line])
        .spawn()
        .map_err(|e| format!("拉起终端失败: {}", e))?;
    Ok(format!("已在新终端窗口启动 {}", tool.name))
}

pub fn install_or_update_ai_tool(tool: &AiToolInfo) -> Result<String, String> {
    let cmd_str = format!("npm install -g {}@latest", tool.package);
    Command::new("cmd")
        .args(["/C", "start", "", "cmd", "/K", &cmd_str])
        .spawn()
        .map_err(|e| format!("拉起 npm 安装失败: {}", e))?;
    Ok(format!("已打开终端执行 {}", cmd_str))
}

fn resolve_node_exe() -> String {
    #[cfg(windows)]
    use std::os::windows::process::CommandExt;
    let mut cmd = Command::new("where");
    cmd.arg("node");
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000);
    if let Ok(out) = cmd.output() {
        if out.status.success() {
            if let Some(first) = String::from_utf8_lossy(&out.stdout).lines().next() {
                let p = first.trim();
                if !p.is_empty() && std::path::Path::new(p).is_file() {
                    return p.to_string();
                }
            }
        }
    }
    "node.exe".to_string()
}

pub fn create_ai_tool_shortcuts(tools: &[AiToolInfo]) -> Result<usize, String> {
    let mut count = 0usize;
    let node_path = resolve_node_exe();
    for t in tools {
        if !t.installed {
            continue;
        }
        let target = if t.is_npm { t.entry_path.as_str() } else { node_path.as_str() };
        let args = if t.is_npm {
            t.launch_args.clone()
        } else {
            format!("\"{}\" {}", t.entry_path, t.launch_args)
        };
        if win_dialog::create_custom_shortcut(&t.name, target, &args).is_ok() {
            count += 1;
        }
    }
    if count == 0 {
        Err("没有已安装的 AI 工具可创建快捷方式".into())
    } else {
        Ok(count)
    }
}
