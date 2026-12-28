use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Visual game tuning DTO bridging Minecraft's `options.txt`, OptiFine `optionsof.txt`, and Sodium `config/sodium-options.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GameOptionsDto {
    pub options_exists: bool,
    pub options_path: String,

    // Core options.txt
    pub render_distance: u32,      // 2..32
    pub simulation_distance: u32,  // 5..32
    pub max_fps: u32,              // 10..260 (260 = unlimited)
    pub enable_vsync: bool,
    pub graphics_mode: u32,        // 0=Fast, 1=Fancy, 2=Fabulous
    pub particles: u32,            // 0=All, 1=Decreased, 2=Minimal
    pub render_clouds: String,     // "true" | "fast" | "false"
    pub entity_shadows: bool,
    pub bob_view: bool,
    pub gamma: f32,                // 0.0..10.0 (10.0 = 1000% Fullbright!)
    pub fov_degrees: u32,          // 30..110 (maps to MC float `(deg-70)/40`)
    pub gui_scale: u32,            // 0=Auto, 1..4
    pub lang: String,              // "zh_cn" | "zh_tw" | "en_us" | "ja_jp"
    pub pause_on_lost_focus: bool,
    pub raw_mouse_input: bool,
    pub mipmap_levels: u32,        // 0..4
    pub biome_blend_radius: u32,   // 0..7

    // OptiFine optionsof.txt
    pub has_optifine: bool,
    pub of_fast_render: bool,
    pub of_fast_math: bool,
    pub of_smooth_fps: bool,
    pub of_dynamic_lights: u32,    // 3=Off, 1=Fast, 2=Fancy

    // Sodium config/sodium-options.json
    pub has_sodium: bool,
    pub sodium_chunk_threads: u32, // 0=Auto
    pub sodium_always_defer_chunk: bool,
    pub sodium_block_face_culling: bool,
    pub sodium_fog_occlusion: bool,
    pub sodium_entity_culling: bool,
    pub sodium_animate_visible_only: bool,
}

impl Default for GameOptionsDto {
    fn default() -> Self {
        Self {
            options_exists: false,
            options_path: String::new(),
            render_distance: 12,
            simulation_distance: 12,
            max_fps: 120,
            enable_vsync: false,
            graphics_mode: 1,
            particles: 0,
            render_clouds: "true".into(),
            entity_shadows: true,
            bob_view: true,
            gamma: 1.0,
            fov_degrees: 70,
            gui_scale: 0,
            lang: "zh_cn".into(),
            pause_on_lost_focus: true,
            raw_mouse_input: true,
            mipmap_levels: 4,
            biome_blend_radius: 2,
            has_optifine: false,
            of_fast_render: false,
            of_fast_math: false,
            of_smooth_fps: false,
            of_dynamic_lights: 3,
            has_sodium: false,
            sodium_chunk_threads: 0,
            sodium_always_defer_chunk: true,
            sodium_block_face_culling: true,
            sodium_fog_occlusion: true,
            sodium_entity_culling: true,
            sodium_animate_visible_only: true,
        }
    }
}

fn parse_kv_file(path: &Path) -> HashMap<String, String> {
    let mut map = HashMap::new();
    if let Ok(txt) = fs::read_to_string(path) {
        for line in txt.lines() {
            if let Some((k, v)) = line.split_once(':') {
                map.insert(k.trim().to_string(), v.trim().to_string());
            }
        }
    }
    map
}

fn write_kv_file_lossless(path: &Path, updates: &[(&str, String)]) -> Result<(), String> {
    let mut lines: Vec<String> = fs::read_to_string(path)
        .map(|s| s.lines().map(|l| l.to_string()).collect())
        .unwrap_or_default();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();

    for line in &mut lines {
        let matched = line.split_once(':').and_then(|(k, _)| {
            let kt = k.trim();
            updates.iter().find(|(uk, _)| *uk == kt).map(|(uk, uv)| ((*uk).to_string(), uv.clone()))
        });
        if let Some((uk, new_val)) = matched {
            *line = format!("{}:{}", uk, new_val);
            seen.insert(uk);
        }
    }
    for (uk, uv) in updates {
        if !seen.contains(*uk) {
            lines.push(format!("{}:{}", uk, uv));
        }
    }
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(path, lines.join("\n") + "\n").map_err(|e| format!("写入 {} 失败: {}", path.display(), e))
}

pub fn load_game_options(game_dir: &Path) -> GameOptionsDto {
    let mut dto = GameOptionsDto::default();
    let opt_path = game_dir.join("options.txt");
    dto.options_exists = opt_path.is_file();
    dto.options_path = opt_path.to_string_lossy().to_string();

    if dto.options_exists {
        let kv = parse_kv_file(&opt_path);
        if let Some(v) = kv.get("renderDistance").and_then(|s| s.parse().ok()) { dto.render_distance = v; }
        if let Some(v) = kv.get("simulationDistance").and_then(|s| s.parse().ok()) { dto.simulation_distance = v; }
        if let Some(v) = kv.get("maxFps").and_then(|s| s.parse().ok()) { dto.max_fps = v; }
        if let Some(v) = kv.get("enableVsync") { dto.enable_vsync = v == "true"; }
        if let Some(v) = kv.get("graphicsMode").and_then(|s| s.parse().ok()) { dto.graphics_mode = v; }
        if let Some(v) = kv.get("particles").and_then(|s| s.parse().ok()) { dto.particles = v; }
        if let Some(v) = kv.get("renderClouds") {
            let clean = v.trim_matches('"');
            dto.render_clouds = match clean {
                "false" | "fast" | "true" => clean.to_string(),
                _ => "true".to_string(),
            };
        }
        if let Some(v) = kv.get("entityShadows") { dto.entity_shadows = v == "true"; }
        if let Some(v) = kv.get("bobView") { dto.bob_view = v == "true"; }
        if let Some(v) = kv.get("gamma").and_then(|s| s.parse::<f32>().ok()).filter(|x| x.is_finite()) { dto.gamma = v.clamp(0.0, 10.0); }
        if let Some(v) = kv.get("fov").and_then(|s| s.parse::<f32>().ok()).filter(|x| x.is_finite()) {
            let deg = (70.0 + v * 40.0).round().clamp(30.0, 110.0) as u32;
            dto.fov_degrees = deg;
        }
        if let Some(v) = kv.get("guiScale").and_then(|s| s.parse().ok()) { dto.gui_scale = v; }
        if let Some(v) = kv.get("lang") {
            let clean = v.trim_matches('"');
            if !clean.is_empty() { dto.lang = clean.to_string(); }
        }
        if let Some(v) = kv.get("pauseOnLostFocus") { dto.pause_on_lost_focus = v == "true"; }
        if let Some(v) = kv.get("rawMouseInput") { dto.raw_mouse_input = v == "true"; }
        if let Some(v) = kv.get("mipmapLevels").and_then(|s| s.parse().ok()) { dto.mipmap_levels = v; }
        if let Some(v) = kv.get("biomeBlendRadius").and_then(|s| s.parse().ok()) { dto.biome_blend_radius = v; }
    }

    let of_path = game_dir.join("optionsof.txt");
    if of_path.is_file() {
        dto.has_optifine = true;
        let kv = parse_kv_file(&of_path);
        if let Some(v) = kv.get("ofFastRender") { dto.of_fast_render = v == "true"; }
        if let Some(v) = kv.get("ofFastMath") { dto.of_fast_math = v == "true"; }
        if let Some(v) = kv.get("ofSmoothFps") { dto.of_smooth_fps = v == "true"; }
        if let Some(v) = kv.get("ofDynamicLights").and_then(|s| s.parse().ok()) { dto.of_dynamic_lights = v; }
    }

    let sod_path = game_dir.join("config").join("sodium-options.json");
    if sod_path.is_file() {
        dto.has_sodium = true;
        if let Ok(raw) = fs::read_to_string(&sod_path) {
            if let Ok(v) = serde_json::from_str::<Value>(&raw) {
                if let Some(perf) = v.get("performance") {
                    if let Some(n) = perf.get("chunk_builder_threads").and_then(|x| x.as_u64()) {
                        dto.sodium_chunk_threads = n as u32;
                    }
                    if let Some(b) = perf.get("always_defer_chunk_updates").and_then(|x| x.as_bool()) {
                        dto.sodium_always_defer_chunk = b;
                    }
                    if let Some(b) = perf.get("use_block_face_culling").and_then(|x| x.as_bool()) {
                        dto.sodium_block_face_culling = b;
                    }
                    if let Some(b) = perf.get("use_fog_occlusion").and_then(|x| x.as_bool()) {
                        dto.sodium_fog_occlusion = b;
                    }
                    if let Some(b) = perf.get("use_entity_culling").and_then(|x| x.as_bool()) {
                        dto.sodium_entity_culling = b;
                    }
                    if let Some(b) = perf.get("animate_only_visible_textures").and_then(|x| x.as_bool()) {
                        dto.sodium_animate_visible_only = b;
                    }
                }
            }
        }
    }

    dto
}

pub fn save_game_options(game_dir: &Path, dto: &GameOptionsDto, write_sodium: bool) -> Result<(), String> {
    let opt_path = game_dir.join("options.txt");
    let fov_raw = ((dto.fov_degrees.clamp(30, 110) as f32) - 70.0) / 40.0;
    let updates: Vec<(&str, String)> = vec![
        ("renderDistance", dto.render_distance.clamp(2, 32).to_string()),
        ("simulationDistance", dto.simulation_distance.clamp(5, 32).to_string()),
        ("maxFps", dto.max_fps.clamp(10, 260).to_string()),
        ("enableVsync", dto.enable_vsync.to_string()),
        ("graphicsMode", dto.graphics_mode.min(2).to_string()),
        ("particles", dto.particles.min(2).to_string()),
        ("renderClouds", format!("\"{}\"", dto.render_clouds.trim_matches('"'))),
        ("entityShadows", dto.entity_shadows.to_string()),
        ("bobView", dto.bob_view.to_string()),
        ("gamma", format!("{:.2}", dto.gamma.clamp(0.0, 10.0))),
        ("fov", format!("{:.4}", fov_raw)),
        ("guiScale", dto.gui_scale.min(4).to_string()),
        ("lang", dto.lang.trim().to_string()),
        ("pauseOnLostFocus", dto.pause_on_lost_focus.to_string()),
        ("rawMouseInput", dto.raw_mouse_input.to_string()),
        ("mipmapLevels", dto.mipmap_levels.min(4).to_string()),
        ("biomeBlendRadius", dto.biome_blend_radius.min(7).to_string()),
    ];
    write_kv_file_lossless(&opt_path, &updates)?;

    let of_path = game_dir.join("optionsof.txt");
    if dto.has_optifine || of_path.is_file() {
        let of_updates = vec![
            ("ofFastRender", dto.of_fast_render.to_string()),
            ("ofFastMath", dto.of_fast_math.to_string()),
            ("ofSmoothFps", dto.of_smooth_fps.to_string()),
            ("ofDynamicLights", dto.of_dynamic_lights.to_string()),
        ];
        write_kv_file_lossless(&of_path, &of_updates)?;
    }

    let sod_path = game_dir.join("config").join("sodium-options.json");
    if write_sodium || dto.has_sodium || sod_path.is_file() {
        let mut root: Value = fs::read_to_string(&sod_path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_else(|| json!({}));
        if !root.is_object() {
            root = json!({});
        }
        let perf = root
            .as_object_mut()
            .unwrap()
            .entry("performance")
            .or_insert_with(|| json!({}));
        if !perf.is_object() {
            *perf = json!({});
        }
        if let Some(map) = perf.as_object_mut() {
            map.insert("chunk_builder_threads".into(), json!(dto.sodium_chunk_threads));
            map.insert("always_defer_chunk_updates".into(), json!(dto.sodium_always_defer_chunk));
            map.insert("use_block_face_culling".into(), json!(dto.sodium_block_face_culling));
            map.insert("use_fog_occlusion".into(), json!(dto.sodium_fog_occlusion));
            map.insert("use_entity_culling".into(), json!(dto.sodium_entity_culling));
            map.insert("animate_only_visible_textures".into(), json!(dto.sodium_animate_visible_only));
        }
        if let Some(parent) = sod_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let pretty = serde_json::to_string_pretty(&root).map_err(|e| e.to_string())?;
        fs::write(&sod_path, pretty).map_err(|e| format!("写入 Sodium 配置失败: {}", e))?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn lossless_options_and_sodium_roundtrip() {
        let ts = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let dir = PathBuf::from(std::env::temp_dir()).join(format!("tsuru_opts_{}", ts));
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("options.txt"),
            "renderDistance:16\nkey_key.jump:key.keyboard.space\ngamma:0.5\n",
        )
        .unwrap();

        let mut dto = load_game_options(&dir);
        assert!(dto.options_exists);
        assert_eq!(dto.render_distance, 16);
        dto.render_distance = 10;
        dto.gamma = 10.0;
        dto.fov_degrees = 90;
        dto.sodium_entity_culling = true;
        save_game_options(&dir, &dto, true).unwrap();

        let raw = fs::read_to_string(dir.join("options.txt")).unwrap();
        assert!(raw.contains("key_key.jump:key.keyboard.space"), "must preserve unknown keybinds");
        assert!(raw.contains("renderDistance:10"));
        assert!(raw.contains("gamma:10.0"));

        let reloaded = load_game_options(&dir);
        assert_eq!(reloaded.render_distance, 10);
        assert_eq!(reloaded.fov_degrees, 90);
        assert!(reloaded.has_sodium);
        assert!(reloaded.sodium_entity_culling);
        let _ = fs::remove_dir_all(&dir);
    }
}
