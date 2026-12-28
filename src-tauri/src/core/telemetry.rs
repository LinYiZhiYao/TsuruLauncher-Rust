use crate::core::config::{tsuru_appdata_dir, LauncherConfig};
use crate::core::minecraft::LocalInstance;
use chrono::{Datelike, Duration, Local, NaiveDate, Timelike};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

static SESSIONS_IO_LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaySession {
    pub instance_id: String,
    pub mc_version: String,
    pub loader: String,
    pub date_ymd: String,
    pub started_unix: i64,
    pub start_hour: u32,
    pub duration_secs: u64,
    pub exit_code: i32,
    pub peak_ram_mb: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct HeatmapDay {
    pub date: String,
    pub minutes: u64,
    pub sessions: u32,
    pub level: u8, // 0..4
}

#[derive(Debug, Clone, Serialize)]
pub struct InstancePlayStat {
    pub instance_id: String,
    pub loader: String,
    pub total_secs: u64,
    pub sessions: u32,
    pub crashes: u32,
    pub peak_ram_mb: u64,
    pub share_pct: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct AchievementItem {
    pub id: String,
    pub title: String,
    pub desc: String,
    pub icon: String,
    pub unlocked: bool,
    pub progress_label: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TelemetryReport {
    pub total_play_seconds: u64,
    pub total_launches: u32,
    pub recorded_sessions: usize,
    pub crash_count: usize,
    pub longest_session_secs: u64,
    pub peak_ram_mb: u64,
    pub current_streak_days: u32,
    pub longest_streak_days: u32,
    pub unlocked_achievements: usize,
    pub total_achievements: usize,
    pub heatmap: Vec<HeatmapDay>,
    pub instance_stats: Vec<InstancePlayStat>,
    pub recent_sessions: Vec<PlaySession>,
    pub achievements: Vec<AchievementItem>,
}

fn sessions_path() -> PathBuf {
    let dir = tsuru_appdata_dir();
    let _ = fs::create_dir_all(&dir);
    dir.join("play_sessions.json")
}

pub fn load_sessions() -> Vec<PlaySession> {
    fs::read_to_string(sessions_path())
        .ok()
        .and_then(|s| serde_json::from_str::<Vec<PlaySession>>(&s).ok())
        .unwrap_or_default()
}

pub fn record_play_session(
    instance_id: &str,
    mc_version: &str,
    loader: &str,
    started_unix: i64,
    duration_secs: u64,
    exit_code: i32,
    peak_ram_mb: u64,
) {
    let _guard = SESSIONS_IO_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut list = load_sessions();
    let dt = chrono::DateTime::from_timestamp(started_unix, 0)
        .map(|d| d.with_timezone(&Local))
        .unwrap_or_else(Local::now);
    list.push(PlaySession {
        instance_id: instance_id.to_string(),
        mc_version: mc_version.to_string(),
        loader: loader.to_string(),
        date_ymd: dt.format("%Y-%m-%d").to_string(),
        started_unix,
        start_hour: dt.hour(),
        duration_secs,
        exit_code,
        peak_ram_mb,
    });
    if list.len() > 800 {
        let drop_n = list.len() - 800;
        list.drain(0..drop_n);
    }
    if let Ok(json) = serde_json::to_string_pretty(&list) {
        let target = sessions_path();
        let tmp = target.with_extension("json.tmp");
        if fs::write(&tmp, &json).is_ok() {
            let _ = fs::rename(&tmp, &target).or_else(|_| fs::write(&target, &json));
        }
    }
}

pub fn build_telemetry_report(
    cfg: &LauncherConfig,
    instances: &[LocalInstance],
    quiz_attempted: usize,
) -> TelemetryReport {
    let sessions = load_sessions();
    let mut day_secs: HashMap<String, u64> = HashMap::new();
    let mut day_cnt: HashMap<String, u32> = HashMap::new();
    let mut inst_map: HashMap<String, (String, u64, u32, u32, u64)> = HashMap::new();
    let mut crash_count = 0usize;
    let mut longest_session_secs = 0u64;
    let mut peak_ram_mb = 0u64;
    let mut night_owl = false;
    let mut active_dates: HashSet<NaiveDate> = HashSet::new();

    for s in &sessions {
        *day_secs.entry(s.date_ymd.clone()).or_insert(0) += s.duration_secs;
        *day_cnt.entry(s.date_ymd.clone()).or_insert(0) += 1;
        if let Ok(nd) = NaiveDate::parse_from_str(&s.date_ymd, "%Y-%m-%d") {
            active_dates.insert(nd);
        }
        if s.exit_code != 0 {
            crash_count += 1;
        }
        if s.duration_secs > longest_session_secs {
            longest_session_secs = s.duration_secs;
        }
        if s.peak_ram_mb > peak_ram_mb {
            peak_ram_mb = s.peak_ram_mb;
        }
        if s.start_hour >= 22 || s.start_hour < 5 {
            night_owl = true;
        }
        let ent = inst_map
            .entry(s.instance_id.clone())
            .or_insert_with(|| (s.loader.clone(), 0, 0, 0, 0));
        ent.1 += s.duration_secs;
        ent.2 += 1;
        if s.exit_code != 0 {
            ent.3 += 1;
        }
        if s.peak_ram_mb > ent.4 {
            ent.4 = s.peak_ram_mb;
        }
    }

    // Seed from cfg.last_launch_unix if user has historical launches before telemetry existed
    if active_dates.is_empty() && cfg.last_launch_unix > 0 {
        if let Some(dt) = chrono::DateTime::from_timestamp(cfg.last_launch_unix, 0) {
            let local_dt = dt.with_timezone(&Local);
            let ymd = local_dt.format("%Y-%m-%d").to_string();
            *day_secs.entry(ymd).or_insert(0) += cfg.total_play_seconds;
            *day_cnt.entry(local_dt.format("%Y-%m-%d").to_string()).or_insert(0) += cfg.total_launches.max(1);
            active_dates.insert(local_dt.date_naive());
            if local_dt.hour() >= 22 || local_dt.hour() < 5 {
                night_owl = true;
            }
        }
    }

    // Build 30-week (210-day) GitHub-style heatmap filling the modal cleanly
    let today = Local::now().date_naive();
    let days_from_mon = today.weekday().num_days_from_monday() as i64;
    let start_day = today - Duration::days(29 * 7 + days_from_mon);
    let total_days = (today - start_day).num_days().max(0) + 1;

    let mut heatmap = Vec::with_capacity(total_days as usize);
    for i in 0..total_days {
        let d = start_day + Duration::days(i);
        let key = d.format("%Y-%m-%d").to_string();
        let mins = day_secs.get(&key).copied().unwrap_or(0) / 60;
        let cnt = day_cnt.get(&key).copied().unwrap_or(0);
        let level = if cnt == 0 && mins == 0 {
            0
        } else if mins < 15 {
            1
        } else if mins < 45 {
            2
        } else if mins < 120 {
            3
        } else {
            4
        };
        heatmap.push(HeatmapDay {
            date: key,
            minutes: mins,
            sessions: cnt,
            level,
        });
    }

    // Compute current & longest streaks
    let mut current_streak_days = 0u32;
    let mut cursor = if active_dates.contains(&today) {
        today
    } else {
        today - Duration::days(1)
    };
    while active_dates.contains(&cursor) {
        current_streak_days += 1;
        cursor -= Duration::days(1);
    }

    let mut sorted_dates: Vec<NaiveDate> = active_dates.into_iter().collect();
    sorted_dates.sort();
    let mut longest_streak_days = 0u32;
    let mut run = 0u32;
    let mut prev: Option<NaiveDate> = None;
    for d in sorted_dates {
        if prev.map(|p| d - p == Duration::days(1)).unwrap_or(false) {
            run += 1;
        } else {
            run = 1;
        }
        if run > longest_streak_days {
            longest_streak_days = run;
        }
        prev = Some(d);
    }

    let total_recorded_secs: u64 = inst_map.values().map(|v| v.1).sum();
    let mut instance_stats: Vec<InstancePlayStat> = inst_map
        .into_iter()
        .map(|(id, (loader, secs, cnt, crashes, peak))| InstancePlayStat {
            instance_id: id,
            loader,
            total_secs: secs,
            sessions: cnt,
            crashes,
            peak_ram_mb: peak,
            share_pct: if total_recorded_secs > 0 {
                ((secs as f64 / total_recorded_secs as f64) * 100.0).round()
            } else {
                0.0
            },
        })
        .collect();
    instance_stats.sort_by(|a, b| b.total_secs.cmp(&a.total_secs));

    let valid_insts = instances.iter().filter(|i| !i.is_broken).count();
    let max_mods = instances.iter().map(|i| i.mod_count).max().unwrap_or(0);
    let backups_dir = tsuru_appdata_dir().join("backups");
    let has_backup = walkdir::WalkDir::new(&backups_dir)
        .max_depth(3)
        .into_iter()
        .flatten()
        .any(|e| {
            e.file_type().is_file()
                && e.file_name()
                    .to_str()
                    .map(|n| n.to_ascii_lowercase().ends_with(".zip"))
                    .unwrap_or(false)
        });

    let total_play = cfg.total_play_seconds.max(total_recorded_secs);
    let total_launches = cfg.total_launches.max(sessions.len() as u32);
    let play_mins = total_play / 60;

    let achievements = vec![
        AchievementItem {
            id: "first_flight".into(),
            title: "初次启程".into(),
            desc: "使用 Tsuru Launcher 成功启动 Minecraft 至少 1 次".into(),
            icon: "play".into(),
            unlocked: total_launches >= 1,
            progress_label: format!("{}/1 次", total_launches.min(1)),
        },
        AchievementItem {
            id: "veteran_10".into(),
            title: "常驻旅人".into(),
            desc: "累计启动游戏达到 10 次".into(),
            icon: "sparkles".into(),
            unlocked: total_launches >= 10,
            progress_label: format!("{}/10 次", total_launches.min(10)),
        },
        AchievementItem {
            id: "hour_club".into(),
            title: "方块沉迷者".into(),
            desc: "累计游玩时长突破 60 分钟".into(),
            icon: "star".into(),
            unlocked: play_mins >= 60,
            progress_label: format!("{}/60 min", play_mins.min(60)),
        },
        AchievementItem {
            id: "collector".into(),
            title: "多版本收藏家".into(),
            desc: "本地管理 3 个及以上的有效游戏实例".into(),
            icon: "layers".into(),
            unlocked: valid_insts >= 3,
            progress_label: format!("{}/3 实例", valid_insts.min(3)),
        },
        AchievementItem {
            id: "mod_alchemist".into(),
            title: "模组炼金术士".into(),
            desc: "单个实例装载 10 个及以上 Mod".into(),
            icon: "cpu".into(),
            unlocked: max_mods >= 10,
            progress_label: format!("{}/10 Mod", max_mods.min(10)),
        },
        AchievementItem {
            id: "safety_first".into(),
            title: "存档守护者".into(),
            desc: "为单人世界创建至少 1 份 ZIP 热备份".into(),
            icon: "archive".into(),
            unlocked: has_backup,
            progress_label: if has_backup { "已达成".into() } else { "0/1 备份".into() },
        },
        AchievementItem {
            id: "streak_3".into(),
            title: "三日连击".into(),
            desc: "连续 3 天打开 Minecraft 冒险".into(),
            icon: "radio".into(),
            unlocked: longest_streak_days >= 3,
            progress_label: format!("{}/3 天", longest_streak_days.min(3)),
        },
        AchievementItem {
            id: "marathon".into(),
            title: "史诗马拉松".into(),
            desc: "单次连续游玩超过 45 分钟".into(),
            icon: "globe".into(),
            unlocked: longest_session_secs >= 45 * 60,
            progress_label: format!("{}/45 min", (longest_session_secs / 60).min(45)),
        },
        AchievementItem {
            id: "night_owl".into(),
            title: "深夜建筑师".into(),
            desc: "在 22:00 ~ 05:00 夜间时段启动游戏".into(),
            icon: "shield".into(),
            unlocked: night_owl,
            progress_label: if night_owl { "已达成".into() } else { "夜间未启".into() },
        },
        AchievementItem {
            id: "python_scholar".into(),
            title: "实验室学霸".into(),
            desc: "在 NCRE 二级 Python 题库完成至少 10 道练习".into(),
            icon: "book".into(),
            unlocked: quiz_attempted >= 10,
            progress_label: format!("{}/10 题", quiz_attempted.min(10)),
        },
    ];

    let unlocked_achievements = achievements.iter().filter(|a| a.unlocked).count();
    let total_achievements = achievements.len();
    let recorded_sessions = sessions.len();
    let recent_sessions: Vec<PlaySession> = sessions.into_iter().rev().take(12).collect();

    TelemetryReport {
        total_play_seconds: total_play,
        total_launches,
        recorded_sessions,
        crash_count,
        longest_session_secs,
        peak_ram_mb,
        current_streak_days,
        longest_streak_days,
        unlocked_achievements,
        total_achievements,
        heatmap,
        instance_stats,
        recent_sessions,
        achievements,
    }
}
