use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Persistent crash-proof Binary Search Bisect session for pinpointing broken Mods in O(log2 N) rounds.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BisectSession {
    pub instance_id: String,
    pub game_dir: String,
    pub original_enabled: Vec<String>,
    pub suspects: Vec<String>,
    pub cleared: Vec<String>,
    pub testing_half: Vec<String>,
    pub parked_half: Vec<String>,
    pub round: u32,
    pub max_rounds_est: u32,
    pub culprit: Option<String>,
    pub status: String, // "active" | "found" | "inconclusive"
    pub history: Vec<String>,
}

fn state_file(game_dir: &Path) -> PathBuf {
    game_dir.join("tsuru_bisect.json")
}

pub fn load_bisect_session(game_dir: &Path) -> Option<BisectSession> {
    let raw = fs::read_to_string(state_file(game_dir)).ok()?;
    serde_json::from_str::<BisectSession>(&raw).ok()
}

fn save_bisect_session(game_dir: &Path, sess: &BisectSession) -> Result<(), String> {
    let json = serde_json::to_string_pretty(sess).map_err(|e| e.to_string())?;
    fs::write(state_file(game_dir), json).map_err(|e| format!("保存二分排查状态失败: {}", e))
}

fn set_mod_enabled_state(mods_dir: &Path, orig_name: &str, enable: bool) -> Result<(), String> {
    let enabled_path = mods_dir.join(orig_name);
    let disabled_path = mods_dir.join(format!("{}.disabled", orig_name));
    if enable {
        if !enabled_path.exists() && disabled_path.exists() {
            fs::rename(&disabled_path, &enabled_path)
                .map_err(|e| format!("无法启用模组 {}（请确认游戏已关闭）: {}", orig_name, e))?;
        }
    } else if enabled_path.exists() && !disabled_path.exists() {
        fs::rename(&enabled_path, &disabled_path)
            .map_err(|e| format!("无法禁用模组 {}（请确认游戏已关闭）: {}", orig_name, e))?;
    }
    Ok(())
}

fn apply_enabled_set(mods_dir: &Path, all_orig: &[String], enabled_names: &[String]) -> Result<(), String> {
    let want: HashSet<&str> = enabled_names.iter().map(|s| s.as_str()).collect();
    for orig in all_orig {
        set_mod_enabled_state(mods_dir, orig, want.contains(orig.as_str()))?;
    }
    Ok(())
}

fn calc_rounds(n: usize) -> u32 {
    if n <= 1 {
        return 0;
    }
    (n as f64).log2().ceil() as u32
}

pub fn start_bisect(instance_id: &str, game_dir: &Path) -> Result<BisectSession, String> {
    let mods_dir = game_dir.join("mods");
    if !mods_dir.is_dir() {
        return Err("当前实例的 mods 目录不存在".into());
    }
    if let Some(existing) = load_bisect_session(game_dir) {
        return Ok(existing);
    }

    let mut enabled: Vec<String> = Vec::new();
    let rd = fs::read_dir(&mods_dir).map_err(|e| e.to_string())?;
    for entry in rd.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let fname = p.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();
        let low = fname.to_ascii_lowercase();
        if low.ends_with(".jar") || low.ends_with(".zip") {
            enabled.push(fname);
        }
    }
    enabled.sort_by_key(|s| s.to_ascii_lowercase());

    if enabled.len() < 2 {
        return Err("至少需要 2 个已启用的模组才能开始二分排查".into());
    }

    let mid = enabled.len() / 2;
    let testing_half = enabled[..mid].to_vec();
    let parked_half = enabled[mid..].to_vec();
    let max_rounds_est = calc_rounds(enabled.len());

    apply_enabled_set(&mods_dir, &enabled, &testing_half)?;

    let sess = BisectSession {
        instance_id: instance_id.to_string(),
        game_dir: game_dir.to_string_lossy().to_string(),
        original_enabled: enabled.clone(),
        suspects: enabled,
        cleared: Vec::new(),
        testing_half: testing_half.clone(),
        parked_half: parked_half.clone(),
        round: 1,
        max_rounds_est,
        culprit: None,
        status: "active".into(),
        history: vec![format!(
            "开始二分排查：共 {} 个已启用模组（预计最多 {} 轮）；第 1 轮已启用前 {} 个、暂禁后 {} 个",
            testing_half.len() + parked_half.len(),
            max_rounds_est,
            testing_half.len(),
            parked_half.len()
        )],
    };
    save_bisect_session(game_dir, &sess)?;
    Ok(sess)
}

pub fn step_bisect(game_dir: &Path, crashed: bool) -> Result<BisectSession, String> {
    let mut sess = load_bisect_session(game_dir)
        .ok_or_else(|| "当前没有正在进行的模组二分排查会话".to_string())?;
    if sess.status != "active" {
        return Ok(sess);
    }
    let mods_dir = game_dir.join("mods");

    let (next_suspects, newly_cleared) = if crashed {
        (sess.testing_half.clone(), sess.parked_half.clone())
    } else {
        (sess.parked_half.clone(), sess.testing_half.clone())
    };

    sess.history.push(format!(
        "第 {} 轮测试 {} 个模组 → {}，排除 {} 个安全模组，剩余怀疑范围 {} 个",
        sess.round,
        sess.testing_half.len(),
        if crashed { "仍然崩溃" } else { "启动正常" },
        newly_cleared.len(),
        next_suspects.len()
    ));

    sess.cleared.extend(newly_cleared);
    sess.suspects = next_suspects;

    if sess.suspects.is_empty() {
        sess.status = "inconclusive".into();
        sess.testing_half.clear();
        sess.parked_half.clear();
        apply_enabled_set(&mods_dir, &sess.original_enabled, &sess.original_enabled)?;
        save_bisect_session(game_dir, &sess)?;
        return Ok(sess);
    }

    if sess.suspects.len() == 1 {
        let culprit = sess.suspects[0].clone();
        sess.culprit = Some(culprit.clone());
        sess.status = "found".into();
        sess.testing_half.clear();
        sess.parked_half.clear();
        // Re-enable all originally enabled mods EXCEPT the culprit!
        let keep_enabled: Vec<String> = sess
            .original_enabled
            .iter()
            .filter(|m| *m != &culprit)
            .cloned()
            .collect();
        apply_enabled_set(&mods_dir, &sess.original_enabled, &keep_enabled)?;
        sess.history.push(format!(
            "精准锁定问题模组：{}（已自动保持其禁用，其余 {} 个模组已全部恢复启用）",
            culprit,
            keep_enabled.len()
        ));
        save_bisect_session(game_dir, &sess)?;
        return Ok(sess);
    }

    let mid = sess.suspects.len() / 2;
    sess.testing_half = sess.suspects[..mid].to_vec();
    sess.parked_half = sess.suspects[mid..].to_vec();
    sess.round += 1;
    apply_enabled_set(&mods_dir, &sess.original_enabled, &sess.testing_half)?;
    save_bisect_session(game_dir, &sess)?;
    Ok(sess)
}

pub fn abort_and_restore_bisect(game_dir: &Path) -> Result<usize, String> {
    let sess = load_bisect_session(game_dir)
        .ok_or_else(|| "没有需要恢复的二分排查状态".to_string())?;
    let mods_dir = game_dir.join("mods");
    let count = sess.original_enabled.len();
    apply_enabled_set(&mods_dir, &sess.original_enabled, &sess.original_enabled)?;
    let _ = fs::remove_file(state_file(game_dir));
    Ok(count)
}

pub fn finish_bisect_keep_disabled(game_dir: &Path) -> Result<String, String> {
    let sess = load_bisect_session(game_dir)
        .ok_or_else(|| "当前没有已完成的排查会话".to_string())?;
    if sess.status != "found" {
        return Err("排查尚未定位完成，请先继续测试或点击「中止并恢复原状」".into());
    }
    let culprit = sess.culprit.unwrap_or_default();
    let _ = fs::remove_file(state_file(game_dir));
    Ok(culprit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn make_temp_dir(tag: &str) -> PathBuf {
        let ts = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let dir = std::env::temp_dir().join(format!("tsuru_bisect_{}_{}", tag, ts));
        fs::create_dir_all(dir.join("mods")).unwrap();
        dir
    }

    #[test]
    fn bisect_pinpoints_culprit_in_log2_rounds_and_restores_others() {
        let dir = make_temp_dir("find");
        for i in 1..=8 {
            fs::write(dir.join("mods").join(format!("mod{:02}.jar", i)), b"jar").unwrap();
        }
        let target = "mod06.jar";
        let mut sess = start_bisect("test-inst", &dir).unwrap();
        assert_eq!(sess.max_rounds_est, 3);
        let mut steps = 0;
        while sess.status == "active" {
            let crashed = sess.testing_half.iter().any(|m| m == target);
            sess = step_bisect(&dir, crashed).unwrap();
            steps += 1;
            assert!(steps <= 4);
        }
        assert_eq!(sess.status, "found");
        assert_eq!(sess.culprit.as_deref(), Some(target));
        // Culprit must remain disabled, all other 7 must be enabled!
        assert!(dir.join("mods").join("mod06.jar.disabled").is_file());
        assert!(!dir.join("mods").join("mod06.jar").exists());
        for i in [1, 2, 3, 4, 5, 7, 8] {
            assert!(dir.join("mods").join(format!("mod{:02}.jar", i)).is_file());
        }
        let _ = finish_bisect_keep_disabled(&dir);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn bisect_abort_restores_every_mod() {
        let dir = make_temp_dir("abort");
        for i in 1..=4 {
            fs::write(dir.join("mods").join(format!("m{}.jar", i)), b"jar").unwrap();
        }
        let _ = start_bisect("test-inst", &dir).unwrap();
        let restored = abort_and_restore_bisect(&dir).unwrap();
        assert_eq!(restored, 4);
        for i in 1..=4 {
            assert!(dir.join("mods").join(format!("m{}.jar", i)).is_file());
        }
        assert!(load_bisect_session(&dir).is_none());
        let _ = fs::remove_dir_all(&dir);
    }
}
