use crate::core::config::{load_instance_profile, LauncherConfig};
use crate::core::game_options;
use crate::core::java::JavaRuntime;
use crate::core::minecraft::LocalInstance;
use crate::core::mods;
use serde::Serialize;
use std::collections::HashSet;
use std::path::Path;
use sysinfo::System;

#[derive(Debug, Clone, Serialize)]
pub struct HardwareSummary {
    pub cpu_brand: String,
    pub cpu_cores: usize,
    pub total_ram_gb: f64,
    pub avail_ram_gb: f64,
    pub gpu_name: String,
    pub recommended_ram_mb: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct FpsDoctorCheck {
    pub id: String,
    pub title: String,
    pub status: String, // "good" | "warn" | "critical"
    pub detail: String,
    pub points_lost: i32,
    pub fix_action: Option<String>,
    pub fix_label: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RecommendedOptMod {
    pub project_id: String,
    pub mod_id: String,
    pub name: String,
    pub desc: String,
    pub installed: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct FpsDoctorReport {
    pub instance_id: String,
    pub loader: String,
    pub mc_version: String,
    pub score: u32,
    pub grade: String, // "S" | "A" | "B" | "C"
    pub hardware: HardwareSummary,
    pub checks: Vec<FpsDoctorCheck>,
    pub opt_mods: Vec<RecommendedOptMod>,
    pub missing_opt_mod_ids: Vec<String>,
}

/// Reads primary Windows GPU name straight from registry in <1ms (zero WMI/PowerShell spawn!).
pub fn detect_windows_gpu() -> String {
    #[cfg(windows)]
    {
        use winreg::enums::HKEY_LOCAL_MACHINE;
        use winreg::RegKey;
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let base = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
        if let Ok(cls) = hklm.open_subkey(base) {
            let mut gpus: Vec<String> = Vec::new();
            for sub in ["0000", "0001", "0002", "0003"] {
                if let Ok(k) = cls.open_subkey(sub) {
                    if let Ok(desc) = k.get_value::<String, _>("DriverDesc") {
                        let d = desc.trim().to_string();
                        if !d.is_empty() && !d.contains("Basic Display") && !d.contains("Virtual") {
                            gpus.push(d);
                        }
                    }
                }
            }
            // Prefer discrete NVIDIA / AMD / Intel Arc over integrated GPU
            if let Some(discrete) = gpus.iter().find(|g| {
                let low = g.to_ascii_lowercase();
                low.contains("nvidia") || low.contains("geforce") || low.contains("rtx") || low.contains("rx ") || low.contains("arc ")
            }) {
                return discrete.clone();
            }
            if let Some(first) = gpus.into_iter().next() {
                return first;
            }
        }
    }
    "集成 / 未知显卡".into()
}

pub fn probe_hardware() -> HardwareSummary {
    let mut sys = System::new();
    sys.refresh_memory();
    sys.refresh_cpu_all();
    let cpu_brand = sys
        .cpus()
        .first()
        .map(|c| c.brand().trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "x86_64 处理器".into());
    let cpu_cores = sys.cpus().len().max(1);
    let total_mb = sys.total_memory() / (1024 * 1024);
    let avail_mb = sys.available_memory() / (1024 * 1024);
    let recommended_ram_mb = if total_mb >= 24_000 {
        6144
    } else if total_mb >= 14_000 {
        4096
    } else if total_mb >= 7_000 {
        3072
    } else {
        2048
    };
    HardwareSummary {
        cpu_brand,
        cpu_cores,
        total_ram_gb: (total_mb as f64) / 1024.0,
        avail_ram_gb: (avail_mb as f64) / 1024.0,
        gpu_name: detect_windows_gpu(),
        recommended_ram_mb,
    }
}

pub fn run_fps_doctor(
    cfg: &LauncherConfig,
    inst: &LocalInstance,
    game_dir: &Path,
    javas: &[JavaRuntime],
) -> FpsDoctorReport {
    let hw = probe_hardware();
    let prof = load_instance_profile(&inst.version_dir);
    let opts = game_options::load_game_options(game_dir);
    let installed_mods = mods::scan_mods_dir(&game_dir.join("mods"));
    let enabled_ids: HashSet<String> = installed_mods
        .iter()
        .filter(|m| !m.disabled)
        .flat_map(|m| {
            let mut v = Vec::new();
            if !m.mod_id.is_empty() {
                v.push(m.mod_id.to_ascii_lowercase());
            }
            v.push(m.file_name.to_ascii_lowercase());
            v
        })
        .collect();

    let mut score: i32 = 100;
    let mut checks: Vec<FpsDoctorCheck> = Vec::new();

    // 1. RAM Allocation Check
    let alloc_mb = if prof.custom_memory {
        prof.max_ram_mb
    } else if cfg.auto_memory {
        hw.recommended_ram_mb
    } else {
        cfg.max_ram_mb
    };
    let total_mb = (hw.total_ram_gb * 1024.0) as u32;
    if alloc_mb < 2048 {
        score -= 18;
        checks.push(FpsDoctorCheck {
            id: "ram".into(),
            title: format!("分配内存偏低 ({} MB)", alloc_mb),
            status: "critical".into(),
            detail: format!("低于 2 GB 极易触发频繁 Full GC 卡顿，建议调整为 {} MB。", hw.recommended_ram_mb),
            points_lost: 18,
            fix_action: Some("fps-fix-ram".into()),
            fix_label: Some(format!("一键设为 {} MB", hw.recommended_ram_mb)),
        });
    } else if alloc_mb > 10240 || (total_mb > 0 && alloc_mb > (total_mb * 75 / 100)) {
        score -= 12;
        checks.push(FpsDoctorCheck {
            id: "ram".into(),
            title: format!("分配内存过高 ({} MB)", alloc_mb),
            status: "warn".into(),
            detail: format!("过高堆内存会挤压系统缓冲并拉长 GC 停顿，建议设为 {} MB。", hw.recommended_ram_mb),
            points_lost: 12,
            fix_action: Some("fps-fix-ram".into()),
            fix_label: Some(format!("调整为 {} MB", hw.recommended_ram_mb)),
        });
    } else {
        checks.push(FpsDoctorCheck {
            id: "ram".into(),
            title: format!("内存分配合理 ({} MB)", alloc_mb),
            status: "good".into(),
            detail: format!("本机共 {:.1} GB 物理内存，当前堆内存处于黄金区间。", hw.total_ram_gb),
            points_lost: 0,
            fix_action: None,
            fix_label: None,
        });
    }

    // 2. Java & Generational ZGC Check (always check missing required Java FIRST!)
    let has_required_java = javas.iter().any(|j| j.major >= inst.required_java);
    let has_java21 = javas.iter().any(|j| j.major >= 21);
    if !has_required_java {
        score -= 20;
        checks.push(FpsDoctorCheck {
            id: "java".into(),
            title: format!("缺少 Java {} 运行时", inst.required_java),
            status: "critical".into(),
            detail: "当前未检测到满足实例要求的 Java 版本，请在版本设置中一键下载 Adoptium JRE。".into(),
            points_lost: 20,
            fix_action: None,
            fix_label: None,
        });
    } else if inst.required_java >= 21 && !cfg.use_generational_zgc && has_java21 {
        score -= 10;
        checks.push(FpsDoctorCheck {
            id: "zgc".into(),
            title: "未开启 Java 21+ 分代 ZGC 低延迟回收".into(),
            status: "warn".into(),
            detail: "本机已有 Java 21+ 且实例适用，开启分代 ZGC 可把 GC 掉帧尖刺从 ~40ms 压到 <1ms。".into(),
            points_lost: 10,
            fix_action: Some("fps-fix-zgc".into()),
            fix_label: Some("一键开启分代 ZGC".into()),
        });
    } else {
        checks.push(FpsDoctorCheck {
            id: "zgc".into(),
            title: format!("Java 运行时就绪 (需 Java {}+)", inst.required_java),
            status: "good".into(),
            detail: if cfg.use_generational_zgc {
                "已开启分代 ZGC 低延迟垃圾回收，帧时间曲线更平稳。".into()
            } else {
                "已检测到匹配的本机 Java 运行时。".into()
            },
            points_lost: 0,
            fix_action: None,
            fix_label: None,
        });
    }

    // 3. In-game options.txt check
    let mut opt_issues: Vec<String> = Vec::new();
    if opts.render_distance > 18 {
        opt_issues.push(format!("渲染距离过高 ({} 区块)", opts.render_distance));
    }
    if opts.enable_vsync {
        opt_issues.push("开启了垂直同步 VSync（可能锁帧并增加输入延迟）".into());
    }
    if opts.max_fps < 60 {
        opt_issues.push(format!("帧率上限过低 ({} FPS)", opts.max_fps));
    }
    if !opt_issues.is_empty() {
        score -= 12;
        checks.push(FpsDoctorCheck {
            id: "options".into(),
            title: "游戏视频设置存在帧率瓶颈".into(),
            status: "warn".into(),
            detail: opt_issues.join("；"),
            points_lost: 12,
            fix_action: Some("fps-fix-options".into()),
            fix_label: Some("一键优化 options.txt".into()),
        });
    } else {
        checks.push(FpsDoctorCheck {
            id: "options".into(),
            title: format!("游戏视频配置健康 ({} 区块 / {} FPS)", opts.render_distance, if opts.max_fps >= 260 { "无限".into() } else { opts.max_fps.to_string() }),
            status: "good".into(),
            detail: "渲染距离与帧率上限处于流畅区间。".into(),
            points_lost: 0,
            fix_action: None,
            fix_label: None,
        });
    }

    // 4. Golden Performance Mod Pack Check
    let low_loader = inst.loader.to_ascii_lowercase();
    let has_mod = |needle: &str| enabled_ids.iter().any(|k| k == needle || k.contains(needle));
    let mut opt_mods: Vec<RecommendedOptMod> = Vec::new();

    if low_loader.contains("fabric") || low_loader.contains("quilt") {
        let pack = [
            ("AANobbMI", "sodium", "Sodium", "新一代 OpenGL 渲染引擎，帧率翻倍核心"),
            ("gvQqBUqZ", "lithium", "Lithium", "逻辑/AI/物理全面无损提速，单人帧率更稳"),
            ("uXXizFIs", "ferritecore", "FerriteCore", "大幅削减方块状态内存占用 (省 30%~50% RAM)"),
            ("NNAgCjsB", "entityculling", "Entity Culling", "异步光线剔除遮挡不可见实体与方块实体"),
            ("5ZwdcRci", "immediatelyfast", "ImmediatelyFast", "加速粒子/GUI/生物/文字批量渲染"),
        ];
        for (pid, mid, name, desc) in pack {
            opt_mods.push(RecommendedOptMod {
                project_id: pid.into(),
                mod_id: mid.into(),
                name: name.into(),
                desc: desc.into(),
                installed: has_mod(mid),
            });
        }
    } else if low_loader.contains("forge") || low_loader.contains("neoforge") {
        let pack = [
            ("sk9rgfiA", "embeddium", "Embeddium", "Sodium 的 Forge/NeoForge 高兼容性重构版"),
            ("uXXizFIs", "ferritecore", "FerriteCore", "大幅削减内存占用，降低 GC 卡顿"),
            ("NNAgCjsB", "entityculling", "Entity Culling", "异步剔除不可见实体，显著提升主城帧数"),
            ("nmDcB62a", "modernfix", "ModernFix", "缩短整合包启动时间并全面优化内存与区块"),
        ];
        for (pid, mid, name, desc) in pack {
            let inst_ok = has_mod(mid) || (mid == "embeddium" && has_mod("sodium"));
            opt_mods.push(RecommendedOptMod {
                project_id: pid.into(),
                mod_id: mid.into(),
                name: name.into(),
                desc: desc.into(),
                installed: inst_ok,
            });
        }
    }

    let missing_opt_mod_ids: Vec<String> = opt_mods
        .iter()
        .filter(|m| !m.installed)
        .map(|m| m.project_id.clone())
        .collect();

    if opt_mods.is_empty() {
        score -= 15;
        checks.push(FpsDoctorCheck {
            id: "loader".into(),
            title: "当前为原版核心（未装优化加载器）".into(),
            status: "warn".into(),
            detail: "安装 Fabric + Sodium 全家桶通常能让 Minecraft 帧率直接暴涨 200%~400%。".into(),
            points_lost: 15,
            fix_action: Some("fps-open-loader".into()),
            fix_label: Some("去装 Fabric 加载器".into()),
        });
    } else if !missing_opt_mod_ids.is_empty() {
        let penalty = (missing_opt_mod_ids.len() as i32 * 7).min(28);
        score -= penalty;
        checks.push(FpsDoctorCheck {
            id: "opt_mods".into(),
            title: format!("缺少 {} 个黄金帧率优化模组", missing_opt_mod_ids.len()),
            status: if missing_opt_mod_ids.len() >= 3 { "critical".into() } else { "warn".into() },
            detail: "补齐下方推荐优化全家桶可大幅提升 FPS 并显著降低显存/内存占用。".into(),
            points_lost: penalty,
            fix_action: Some("fps-install-all-mods".into()),
            fix_label: Some(format!("一键补齐 {} 个优化 Mod", missing_opt_mod_ids.len())),
        });
    } else {
        checks.push(FpsDoctorCheck {
            id: "opt_mods".into(),
            title: "黄金性能优化全家桶已全部就位".into(),
            status: "good".into(),
            detail: "渲染剔除、内存压缩与实体优化模组全部已启用。".into(),
            points_lost: 0,
            fix_action: None,
            fix_label: None,
        });
    }

    let final_score = score.clamp(0, 100) as u32;
    let grade = if final_score >= 90 {
        "S"
    } else if final_score >= 75 {
        "A"
    } else if final_score >= 55 {
        "B"
    } else {
        "C"
    }
    .to_string();

    FpsDoctorReport {
        instance_id: inst.id.clone(),
        loader: inst.loader.clone(),
        mc_version: inst.mc_version.clone(),
        score: final_score,
        grade,
        hardware: hw,
        checks,
        opt_mods,
        missing_opt_mod_ids,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn fps_doctor_flags_low_ram_and_missing_fabric_mods() {
        let ts = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let dir = PathBuf::from(std::env::temp_dir()).join(format!("tsuru_fps_{}", ts));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("options.txt"), "renderDistance:24\nenableVsync:true\nmaxFps:30\n").unwrap();

        let mut cfg = LauncherConfig::default();
        cfg.auto_memory = false;
        cfg.max_ram_mb = 1024;
        cfg.use_generational_zgc = false;

        let inst = LocalInstance {
            id: "1.21.4-Fabric".into(),
            mc_version: "1.21.4".into(),
            loader: "Fabric".into(),
            loader_version: "0.16.10".into(),
            release_type: "release".into(),
            required_java: 21,
            version_dir: dir.clone(),
            mod_count: 0,
            last_modified_unix: 0,
            is_broken: false,
            has_modpack_meta: false,
            has_servers_dat: false,
        };
        let javas = vec![JavaRuntime {
            path: PathBuf::from("javaw.exe"),
            major: 21,
            version_raw: "21.0.5".into(),
            vendor: "Temurin".into(),
        }];

        let rep = run_fps_doctor(&cfg, &inst, &dir, &javas);
        assert!(rep.score < 60, "expected low score for misconfigured instance, got {}", rep.score);
        assert_eq!(rep.missing_opt_mod_ids.len(), 5);
        assert!(rep.checks.iter().any(|c| c.fix_action.as_deref() == Some("fps-fix-ram")));
        assert!(rep.checks.iter().any(|c| c.fix_action.as_deref() == Some("fps-fix-zgc")));
        assert!(rep.checks.iter().any(|c| c.fix_action.as_deref() == Some("fps-fix-options")));
        assert!(rep.checks.iter().any(|c| c.fix_action.as_deref() == Some("fps-install-all-mods")));
        let _ = fs::remove_dir_all(&dir);
    }
}
