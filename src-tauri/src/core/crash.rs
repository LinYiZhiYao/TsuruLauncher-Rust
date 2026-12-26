use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct CrashDiagnosis {
    pub title: &'static str,
    pub severity: &'static str,
    pub explanation: &'static str,
    pub fix_hint: &'static str,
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
