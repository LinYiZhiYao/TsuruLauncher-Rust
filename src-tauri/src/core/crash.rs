use chrono::{DateTime, Local};
use serde::Serialize;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize)]
pub struct CrashDiagnosis {
    pub title: &'static str,
    pub severity: &'static str,
    pub explanation: &'static str,
    pub fix_hint: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct LatestCrashFile {
    pub path: String,
    pub file_name: String,
    pub modified_label: String,
    pub content: String,
}

/// Complete 13-rule offline Minecraft crash log analyzer (1:1 with WPF `LabPage.xaml.cs` + `CrashAnalyzerService.cs`).
pub fn analyze_crash_log(raw: &str) -> Vec<CrashDiagnosis> {
    let text = raw.trim();
    if text.is_empty() {
        return Vec::new();
    }
    let lower = text.to_ascii_lowercase();
    let mut hits = Vec::new();

    if lower.contains("outofmemoryerror") || lower.contains("java heap space") || lower.contains("gc overhead limit") {
        hits.push(CrashDiagnosis {
            title: "内存不足 (OutOfMemoryError)",
            severity: "严重",
            explanation: "JVM 分配给游戏的最大堆内存不足，加载大型整合包或高清光影时发生溢出。",
            fix_hint: "前往「版本设置 → Java 及内存」调高最大内存（建议 4096~8192 MB，勿超过物理内存 75%）。",
        });
    }
    if lower.contains("unsupportedclassversionerror") || lower.contains("class file version") {
        hits.push(CrashDiagnosis {
            title: "Java 版本不兼容 (UnsupportedClassVersionError)",
            severity: "严重",
            explanation: "当前选用的 Java 版本低于该 Minecraft 版本或 Mod 所需的字节码版本（52=J8, 61=J17, 65=J21, 69=J25）。",
            fix_hint: "前往「设置 → Java 管理」点击 Adoptium 一键安装推荐版本，或在版本设置点击「自动匹配」。",
        });
    }
    if lower.contains("nosuchmethoderror") || lower.contains("noclassdeffounderror") || lower.contains("classnotfoundexception") {
        hits.push(CrashDiagnosis {
            title: "模组 API 不兼容 / 缺类 (NoSuchMethod / ClassNotFound)",
            severity: "严重",
            explanation: "某模组与当前 Minecraft 或前置库（如 Fabric API / Cloth Config / Architectury）版本不匹配。",
            fix_hint: "在「版本设置 → 内容与 Mod」执行「检查 Mod 更新」，或核对前置模组是否对应当前 MC 版本。",
        });
    }
    if lower.contains("mixin") && (lower.contains("apply") || lower.contains("injection") || lower.contains("failed") || lower.contains("critical")) {
        hits.push(CrashDiagnosis {
            title: "Mixin 注入冲突",
            severity: "严重",
            explanation: "两个或多个模组试图修改同一个游戏核心类，或某模组版本与加载器冲突。",
            fix_hint: "检查下方提取的 Caused by 关键报错行中的 Mod ID，在「内容与 Mod」中先禁用对应模组排查。",
        });
    }
    if lower.contains("duplicate") && lower.contains("mod") {
        hits.push(CrashDiagnosis {
            title: "发现重复的模组文件 (Duplicate Mods)",
            severity: "高危",
            explanation: "mods 目录下同时存在同一模组的两个不同版本 JAR。",
            fix_hint: "进入「版本设置 → 内容与 Mod」删除旧版本的重复模组文件。",
        });
    }
    if lower.contains("modresolutionexception") || lower.contains("missing or unsupported") || lower.contains("requires") && lower.contains("version") {
        hits.push(CrashDiagnosis {
            title: "缺少前置依赖模组 (Missing Dependency)",
            severity: "高危",
            explanation: "Fabric/Forge 加载器检测到模组声明的必需前置未安装或版本过低。",
            fix_hint: "前往「资源」页搜索缺失的前置库（如 Fabric API / GeckoLib / Kotlin），在安装时勾选「同时下载依赖项」。",
        });
    }
    if lower.contains("glfw") || lower.contains("opengl") || lower.contains("pixel format") || lower.contains("nvoglv64") || lower.contains("atio6axx") {
        hits.push(CrashDiagnosis {
            title: "显卡驱动 / OpenGL 渲染异常",
            severity: "高危",
            explanation: "显卡驱动过旧、独显未接管或光影不兼容导致 OpenGL 上下文创建失败或崩溃。",
            fix_hint: "更新 NVIDIA/AMD/Intel 官方显卡驱动，双显卡笔记本在系统图形设置中为 javaw.exe 指定高性能独显。",
        });
    }
    if lower.contains("could not find or load main class") {
        hits.push(CrashDiagnosis {
            title: "主类缺失或核心文件损坏",
            severity: "严重",
            explanation: "版本 JSON 指向的运行库尚未完整下载或文件路径被破坏。",
            fix_hint: "前往「下载」页重新安装该游戏版本以补全运行库并执行 SHA-1 校验。",
        });
    }
    if lower.contains("accessdeniedexception") || lower.contains("permission denied") {
        hits.push(CrashDiagnosis {
            title: "文件访问被拒绝 (AccessDenied)",
            severity: "警告",
            explanation: "游戏目录文件被杀毒软件锁定、只读，或上一个 Minecraft 进程尚未彻底退出。",
            fix_hint: "在任务管理器结束残留的 javaw.exe，并将 .minecraft 目录加入杀软白名单。",
        });
    }
    if lower.contains("zipexception") || lower.contains("invalid loc header") || lower.contains("error in opening zip") {
        hits.push(CrashDiagnosis {
            title: "JAR / ZIP 压缩包损坏",
            severity: "高危",
            explanation: "某个模组或游戏库下载中断导致文件不完整。",
            fix_hint: "对照报错文件名删除损坏的 .jar 并重新从资源站下载。",
        });
    }
    if lower.contains("authlib") || lower.contains("yggdrasil") || lower.contains("invalid session") {
        hits.push(CrashDiagnosis {
            title: "外置登录 / 正版会话验证失败",
            severity: "警告",
            explanation: "authlib-injector 注入失败、外置皮肤站不可达，或微软会话令牌已过期。",
            fix_hint: "在设置页测试外置服务器连接，或重新登录对应账号刷新令牌。",
        });
    }
    if lower.contains("sockettimeoutexception") || lower.contains("unknownhostexception") || lower.contains("connection refused") {
        hits.push(CrashDiagnosis {
            title: "网络连接超时或被拒绝",
            severity: "提示",
            explanation: "联机服务器离线、端口未开放或系统代理配置异常。",
            fix_hint: "先用首页右侧「服务器直连与测速」探测目标地址连通性。",
        });
    }
    if lower.contains("iris") || lower.contains("optifine") || lower.contains("shader") {
        hits.push(CrashDiagnosis {
            title: "光影 / 渲染优化模组冲突",
            severity: "警告",
            explanation: "OptiFine 与 Sodium/Iris 同时存在，或光影包与当前版本不兼容。",
            fix_hint: "Fabric 推荐使用 Sodium + Iris，切勿与 OptiFine 混装；尝试切换或暂时关闭光影包。",
        });
    }

    if hits.is_empty() {
        hits.push(CrashDiagnosis {
            title: "未命中常见特征，建议查看关键异常堆栈",
            severity: "提示",
            explanation: "可重点排查日志中第一处 Exception / Caused by / FATAL 附近出现的模组 ID。",
            fix_hint: "也可在实时启动日志点击「上传 mclo.gs」生成脱敏链接发给社区协助定位。",
        });
    }
    hits
}

/// Extracts the first key exception line (`Exception in thread` / `Caused by:` / `FATAL`) from raw crash log.
pub fn extract_key_exception_line(raw: &str) -> Option<String> {
    for line in raw.lines() {
        let t = line.trim();
        if t.contains("Caused by:")
            || t.contains("Exception in thread")
            || t.contains("FATAL")
            || t.contains("Error:")
        {
            return Some(t.chars().take(180).collect());
        }
    }
    None
}

/// Redacts Windows usernames (`C:\Users\<name>\`), Minecraft access tokens, and session IDs.
pub fn sanitize_crash_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for line in raw.lines() {
        let mut s = line.to_string();
        // Redact C:\Users\<name>\ or C:/Users/<name>/
        for sep in ['\\', '/'] {
            let needle = format!("Users{}", sep);
            let mut search_from = 0usize;
            while let Some(pos) = s[search_from..].find(&needle) {
                let abs = search_from + pos + needle.len();
                if let Some(end_rel) = s[abs..].find(sep) {
                    if end_rel > 0 && &s[abs..abs + end_rel] != "<USER>" {
                        s.replace_range(abs..abs + end_rel, "<USER>");
                        search_from = abs + "<USER>".len();
                        continue;
                    }
                }
                search_from = abs;
            }
        }
        // Redact --accessToken <value>
        if let Some(idx) = s.find("--accessToken ") {
            let start = idx + "--accessToken ".len();
            let end = s[start..].find(' ').map(|o| start + o).unwrap_or(s.len());
            s.replace_range(start..end, "<REDACTED>");
        }
        if let Some(idx) = s.find("Session ID is token:") {
            let start = idx + "Session ID is token:".len();
            let end = s[start..].find(')').map(|o| start + o).unwrap_or(s.len());
            s.replace_range(start..end, "<REDACTED>");
        }
        out.push_str(&s);
        out.push('\n');
    }
    out
}

/// Finds the newest crash report in `crash-reports/` (or falls back to `logs/latest.log`).
pub fn load_latest_crash_report(game_dir: &Path) -> Result<LatestCrashFile, String> {
    let mut candidates: Vec<(std::time::SystemTime, std::path::PathBuf)> = Vec::new();
    let crash_dir = game_dir.join("crash-reports");
    if let Ok(rd) = fs::read_dir(&crash_dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_file() {
                let mtime = e
                    .metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::UNIX_EPOCH);
                candidates.push((mtime, p));
            }
        }
    }
    candidates.sort_by(|a, b| b.0.cmp(&a.0));

    let chosen = candidates
        .into_iter()
        .next()
        .map(|(t, p)| (t, p))
        .or_else(|| {
            let latest = game_dir.join("logs").join("latest.log");
            if latest.is_file() {
                let t = fs::metadata(&latest)
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::UNIX_EPOCH);
                Some((t, latest))
            } else {
                None
            }
        })
        .ok_or_else(|| "当前实例的 crash-reports 和 logs/latest.log 均不存在".to_string())?;

    let raw_bytes = fs::read(&chosen.1).map_err(|e| format!("读取崩溃文件失败: {}", e))?;
    let text = String::from_utf8_lossy(&raw_bytes).to_string();
    // Keep at most the last 32KB if latest.log is huge (safe on UTF-8 char boundaries!)
    let trimmed = if text.len() > 32_768 {
        let mut start = text.len() - 32_768;
        while start < text.len() && !text.is_char_boundary(start) {
            start += 1;
        }
        let boundary = text[start..].find('\n').map(|o| start + o + 1).unwrap_or(start);
        text[boundary..].to_string()
    } else {
        text
    };
    let dt: DateTime<Local> = chosen.0.into();
    Ok(LatestCrashFile {
        path: chosen.1.to_string_lossy().to_string(),
        file_name: chosen
            .1
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("crash.txt")
            .to_string(),
        modified_label: dt.format("%Y-%m-%d %H:%M").to_string(),
        content: sanitize_crash_text(&trimmed),
    })
}

/// Builds a concise, token-efficient, privacy-redacted Markdown prompt ready to paste into ChatGPT / Claude / DeepSeek.
#[allow(clippy::too_many_arguments)]
pub fn build_ai_crash_prompt(
    raw: &str,
    instance_id: &str,
    mc_version: &str,
    loader: &str,
    java_info: &str,
    ram_mb: u32,
    gpu_name: &str,
    enabled_mods: &[String],
) -> String {
    let clean = sanitize_crash_text(raw);
    let diags = analyze_crash_log(&clean);
    let key_exc = extract_key_exception_line(&clean);

    // Extract key stacktrace window around first exception/fatal + last 30 lines
    let lines: Vec<&str> = clean.lines().collect();
    let mut excerpt: Vec<&str> = Vec::new();
    if let Some(pos) = lines.iter().position(|l| {
        l.contains("Caused by:")
            || l.contains("Exception")
            || l.contains("FATAL")
            || l.contains("Error:")
            || l.contains("Description:")
    }) {
        let lo = pos.saturating_sub(3);
        let hi = (pos + 42).min(lines.len());
        excerpt.extend_from_slice(&lines[lo..hi]);
    }
    if excerpt.len() < 20 {
        let tail_start = lines.len().saturating_sub(45);
        excerpt = lines[tail_start..].to_vec();
    }

    let mut md = String::new();
    md.push_str("请你作为资深 Minecraft 模组与 JVM 排障专家，帮我定位以下崩溃的根本原因，并给出精确到具体 Mod 文件或配置的修复步骤（请用简体中文分点作答）：\n\n");
    md.push_str("### 1. 运行环境（已自动脱敏）\n");
    md.push_str(&format!("- **实例**：`{}` ({} / MC {})\n", instance_id, loader, mc_version));
    md.push_str(&format!("- **Java**：`{}` | **分配内存**：`{} MB`\n", java_info, ram_mb));
    md.push_str(&format!("- **显卡**：`{}`\n", gpu_name));
    md.push_str(&format!("- **已启用模组数**：{}\n", enabled_mods.len()));

    if let Some(ke) = key_exc {
        md.push_str(&format!("\n### 2. 提取到的核心异常行\n```text\n{}\n```\n", ke));
    }
    if !diags.is_empty() {
        md.push_str("\n### 3. 本地离线规则初诊\n");
        for d in diags.iter().take(4) {
            md.push_str(&format!("- **[{}] {}**：{}\n", d.severity, d.title, d.explanation));
        }
    }
    if !enabled_mods.is_empty() {
        md.push_str("\n### 4. 已启用模组清单\n");
        let show_n = enabled_mods.len().min(60);
        md.push_str(&enabled_mods[..show_n].join(", "));
        if enabled_mods.len() > show_n {
            md.push_str(&format!(" ...（另含 {} 个）", enabled_mods.len() - show_n));
        }
        md.push('\n');
    }
    md.push_str("\n### 5. 关键报错堆栈摘录\n```log\n");
    md.push_str(&excerpt.join("\n"));
    md.push_str("\n```\n");
    md
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_windows_user_and_tokens() {
        let sample = "java.io.IOException: C:\\Users\\Alice\\AppData\\test.jar\n--accessToken secret_jwt_12345 --uuid abc\n(Session ID is token:xyz999:uuid)\n";
        let clean = sanitize_crash_text(sample);
        assert!(!clean.contains("Alice"));
        assert!(clean.contains("C:\\Users\\<USER>\\AppData\\test.jar"));
        assert!(!clean.contains("secret_jwt_12345"));
        assert!(!clean.contains("xyz999"));
    }

    #[test]
    fn builds_structured_ai_prompt() {
        let raw = "java.lang.OutOfMemoryError: Java heap space\n\tat net.minecraft.Main.main(Main.java:10)\n";
        let prompt = build_ai_crash_prompt(
            raw,
            "1.21.4-Fabric",
            "1.21.4",
            "Fabric",
            "Java 21",
            2048,
            "RTX 5060",
            &["sodium 0.6.0".into(), "lithium 0.14.0".into()],
        );
        assert!(prompt.contains("OutOfMemoryError"));
        assert!(prompt.contains("sodium 0.6.0"));
        assert!(prompt.contains("1.21.4-Fabric"));
    }

    #[test]
    fn loads_large_utf8_crash_report_without_char_boundary_panic() {
        let ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let dir = std::env::temp_dir().join(format!("tsuru_utf8_crash_{}", ts));
        fs::create_dir_all(dir.join("crash-reports")).unwrap();
        let line = "§c[错误] 中文模组加载失败测试行\n";
        let big = line.repeat(2000); // >60KB multi-byte UTF-8
        fs::write(dir.join("crash-reports").join("crash-big.txt"), &big).unwrap();
        let loaded = load_latest_crash_report(&dir).expect("should slice safely on char boundary");
        assert!(!loaded.content.is_empty());
        assert!(loaded.content.len() <= 33_000);
        let _ = fs::remove_dir_all(&dir);
    }
}
