use crate::core::minecraft;
use serde::Serialize;
use std::fs;
use std::path::Path;
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize)]
pub struct StorageCategory {
    pub key: String,
    pub label: String,
    pub bytes: u64,
    pub color: String,
    pub item_count: usize,
    pub cleanable: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct InstanceStorageRow {
    pub id: String,
    pub loader: String,
    pub mc_version: String,
    pub total_bytes: u64,
    pub mods_bytes: u64,
    pub saves_bytes: u64,
    pub logs_bytes: u64,
    pub path: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct StorageReport {
    pub total_bytes: u64,
    pub cleanable_bytes: u64,
    pub mc_dir: String,
    pub categories: Vec<StorageCategory>,
    pub instances: Vec<InstanceStorageRow>,
}

fn dir_stats(dir: &Path) -> (u64, usize) {
    if !dir.exists() {
        return (0, 0);
    }
    let mut bytes = 0u64;
    let mut count = 0usize;
    for entry in WalkDir::new(dir).max_depth(8).into_iter().flatten() {
        if entry.file_type().is_file() {
            count += 1;
            if let Ok(md) = entry.metadata() {
                bytes = bytes.saturating_add(md.len());
            }
        }
    }
    (bytes, count)
}

pub fn analyze_storage(mc_dir: &Path, appdata_dir: &Path, cache_dir: &Path) -> StorageReport {
    let (assets_b, assets_n) = dir_stats(&mc_dir.join("assets"));
    let (libs_b, libs_n) = dir_stats(&mc_dir.join("libraries"));
    let (root_logs_b, root_logs_n) = dir_stats(&mc_dir.join("logs"));
    let (root_crash_b, root_crash_n) = dir_stats(&mc_dir.join("crash-reports"));
    let (backups_b, backups_n) = dir_stats(&appdata_dir.join("backups"));
    let (cache_b, cache_n) = dir_stats(cache_dir);

    let local_instances = minecraft::scan_local_instances(mc_dir);
    let mut inst_rows: Vec<InstanceStorageRow> = Vec::new();
    let mut total_inst_logs_b = 0u64;
    let mut total_inst_logs_n = 0usize;
    let mut total_versions_b = 0u64;
    let mut total_versions_n = 0usize;

    for inst in local_instances {
        let (tot_b, tot_n) = dir_stats(&inst.version_dir);
        let (mods_b, _) = dir_stats(&inst.version_dir.join("mods"));
        let (saves_b, _) = dir_stats(&inst.version_dir.join("saves"));
        let (l_b, l_n) = dir_stats(&inst.version_dir.join("logs"));
        let (c_b, c_n) = dir_stats(&inst.version_dir.join("crash-reports"));
        let logs_combined = l_b.saturating_add(c_b);
        total_inst_logs_b = total_inst_logs_b.saturating_add(logs_combined);
        total_inst_logs_n += l_n + c_n;
        total_versions_b = total_versions_b.saturating_add(tot_b.saturating_sub(logs_combined));
        total_versions_n += tot_n.saturating_sub(l_n + c_n);

        inst_rows.push(InstanceStorageRow {
            id: inst.id,
            loader: inst.loader,
            mc_version: inst.mc_version,
            total_bytes: tot_b,
            mods_bytes: mods_b,
            saves_bytes: saves_b,
            logs_bytes: logs_combined,
            path: inst.version_dir.to_string_lossy().to_string(),
        });
    }
    inst_rows.sort_by(|a, b| b.total_bytes.cmp(&a.total_bytes));

    // Also include shared root mods/saves if non-isolated!
    let (root_mods_b, root_mods_n) = dir_stats(&mc_dir.join("mods"));
    let (root_saves_b, root_saves_n) = dir_stats(&mc_dir.join("saves"));
    let versions_and_content_b = total_versions_b
        .saturating_add(root_mods_b)
        .saturating_add(root_saves_b);
    let versions_and_content_n = total_versions_n + root_mods_n + root_saves_n;

    let logs_total_b = root_logs_b
        .saturating_add(root_crash_b)
        .saturating_add(total_inst_logs_b);
    let logs_total_n = root_logs_n + root_crash_n + total_inst_logs_n;

    let categories = vec![
        StorageCategory {
            key: "instances".into(),
            label: "实例、模组与存档".into(),
            bytes: versions_and_content_b,
            color: "#10B981".into(),
            item_count: versions_and_content_n,
            cleanable: false,
        },
        StorageCategory {
            key: "assets".into(),
            label: "游戏材质与音频 (assets)".into(),
            bytes: assets_b,
            color: "#3B82F6".into(),
            item_count: assets_n,
            cleanable: false,
        },
        StorageCategory {
            key: "libraries".into(),
            label: "运行库 (libraries)".into(),
            bytes: libs_b,
            color: "#8B5CF6".into(),
            item_count: libs_n,
            cleanable: false,
        },
        StorageCategory {
            key: "backups".into(),
            label: "世界 ZIP 备份".into(),
            bytes: backups_b,
            color: "#F59E0B".into(),
            item_count: backups_n,
            cleanable: false,
        },
        StorageCategory {
            key: "logs".into(),
            label: "日志与崩溃报告".into(),
            bytes: logs_total_b,
            color: "#EF4444".into(),
            item_count: logs_total_n,
            cleanable: true,
        },
        StorageCategory {
            key: "cache".into(),
            label: "启动器下载缓存".into(),
            bytes: cache_b,
            color: "#06B6D4".into(),
            item_count: cache_n,
            cleanable: true,
        },
    ];

    let total_bytes: u64 = categories.iter().map(|c| c.bytes).sum();
    let cleanable_bytes: u64 = categories.iter().filter(|c| c.cleanable).map(|c| c.bytes).sum();

    StorageReport {
        total_bytes,
        cleanable_bytes,
        mc_dir: mc_dir.to_string_lossy().to_string(),
        categories,
        instances: inst_rows,
    }
}

fn clean_log_dir(dir: &Path) -> (u64, usize) {
    if !dir.is_dir() {
        return (0, 0);
    }
    let mut freed = 0u64;
    let mut removed = 0usize;
    if let Ok(rd) = fs::read_dir(dir) {
        for entry in rd.flatten() {
            let p = entry.path();
            if !p.is_file() {
                continue;
            }
            let len = entry.metadata().map(|m| m.len()).unwrap_or(0);
            if fs::remove_file(&p).is_ok() {
                freed = freed.saturating_add(len);
                removed += 1;
            }
        }
    }
    (freed, removed)
}

/// Cleans log files and crash-reports across `.minecraft` and every version directory.
pub fn clean_old_logs_and_crashes(mc_dir: &Path) -> (u64, usize) {
    let mut freed = 0u64;
    let mut removed = 0usize;
    for sub in ["logs", "crash-reports"] {
        let (b, n) = clean_log_dir(&mc_dir.join(sub));
        freed = freed.saturating_add(b);
        removed += n;
    }
    let vers_dir = mc_dir.join("versions");
    if let Ok(rd) = fs::read_dir(&vers_dir) {
        for entry in rd.flatten() {
            let vp = entry.path();
            if vp.is_dir() {
                for sub in ["logs", "crash-reports"] {
                    let (b, n) = clean_log_dir(&vp.join(sub));
                    freed = freed.saturating_add(b);
                    removed += n;
                }
            }
        }
    }
    (freed, removed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn analyzes_and_cleans_logs_accurately() {
        let ts = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = PathBuf::from(std::env::temp_dir()).join(format!("tsuru_store_{}", ts));
        let mc = root.join("mc");
        let app = root.join("app");
        let cache = root.join("cache");
        fs::create_dir_all(mc.join("logs")).unwrap();
        fs::create_dir_all(mc.join("crash-reports")).unwrap();
        fs::create_dir_all(mc.join("assets")).unwrap();
        fs::create_dir_all(cache.clone()).unwrap();
        fs::write(mc.join("logs").join("old.log.gz"), vec![0u8; 4096]).unwrap();
        fs::write(mc.join("crash-reports").join("crash-1.txt"), vec![1u8; 2048]).unwrap();
        fs::write(mc.join("assets").join("obj.bin"), vec![2u8; 8192]).unwrap();

        let rep = analyze_storage(&mc, &app, &cache);
        assert_eq!(rep.total_bytes, 4096 + 2048 + 8192);
        assert_eq!(rep.cleanable_bytes, 4096 + 2048);

        let (freed, count) = clean_old_logs_and_crashes(&mc);
        assert_eq!(freed, 4096 + 2048);
        assert_eq!(count, 2);

        let rep2 = analyze_storage(&mc, &app, &cache);
        assert_eq!(rep2.cleanable_bytes, 0);
        assert_eq!(rep2.total_bytes, 8192);
        let _ = fs::remove_dir_all(&root);
    }
}
