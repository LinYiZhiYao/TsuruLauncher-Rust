use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;

#[allow(dead_code)]
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct JavaRuntime {
    pub path: PathBuf,
    pub major: u32,
    pub version_raw: String,
    pub vendor: String,
}

/// Scans standard Windows Java locations, `.minecraft/runtime`, `JAVA_HOME`, and `PATH`.
pub fn detect_java_runtimes(minecraft_dir: &Path) -> Vec<JavaRuntime> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    let mut push_if_exists = |p: PathBuf| {
        if p.is_file() {
            let key = p.to_string_lossy().to_ascii_lowercase();
            if seen.insert(key) {
                candidates.push(p);
            }
        }
    };

    // 1. JAVA_HOME (prefer javaw.exe; fallback to java.exe only if javaw.exe absent)
    if let Ok(jh) = std::env::var("JAVA_HOME") {
        let base = PathBuf::from(jh).join("bin");
        let javaw = base.join("javaw.exe");
        if javaw.is_file() {
            push_if_exists(javaw);
        } else {
            push_if_exists(base.join("java.exe"));
        }
    }

    // 2. Program Files / Program Files (x86) / LocalAppData common JDK vendors
    let search_roots = [
        PathBuf::from(r"C:\Program Files\Java"),
        PathBuf::from(r"C:\Program Files\Eclipse Adoptium"),
        PathBuf::from(r"C:\Program Files\Microsoft"),
        PathBuf::from(r"C:\Program Files\Zulu"),
        PathBuf::from(r"C:\Program Files\BellSoft"),
        PathBuf::from(r"C:\Program Files\Amazon Corretto"),
        PathBuf::from(r"C:\Program Files (x86)\Java"),
        crate::core::config::tsuru_appdata_dir().join("runtime"),
        minecraft_dir.join("runtime"),
    ];

    for root in search_roots {
        if !root.is_dir() {
            continue;
        }
        for entry in walkdir::WalkDir::new(root).max_depth(6).into_iter().flatten() {
            if entry.file_type().is_file() {
                if let Some(name) = entry.file_name().to_str() {
                    if name.eq_ignore_ascii_case("javaw.exe") {
                        push_if_exists(entry.into_path());
                    }
                }
            }
        }
    }

    // 3. PATH lookup
    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            push_if_exists(dir.join("javaw.exe"));
        }
    }

    let mut results = Vec::new();
    for path in candidates {
        if let Some(rt) = probe_java(&path) {
            results.push(rt);
        }
    }

    results.sort_by(|a, b| b.major.cmp(&a.major).then_with(|| a.path.cmp(&b.path)));
    results
}

pub fn probe_java(javaw_or_java: &Path) -> Option<JavaRuntime> {
    // javaw.exe suppresses stderr on Windows; probe sibling java.exe when present
    let probe_bin = if javaw_or_java
        .file_name()
        .and_then(|s| s.to_str())
        .map(|s| s.eq_ignore_ascii_case("javaw.exe"))
        .unwrap_or(false)
    {
        let sibling = javaw_or_java.with_file_name("java.exe");
        if sibling.is_file() {
            sibling
        } else {
            javaw_or_java.to_path_buf()
        }
    } else {
        javaw_or_java.to_path_buf()
    };

    #[cfg(windows)]
    use std::os::windows::process::CommandExt;

    let mut cmd = Command::new(&probe_bin);
    cmd.arg("-version");
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW

    let output = cmd.output().ok()?;
    if !output.status.success() {
        return None;
    }
    let combined = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );

    let version_raw = extract_quoted(&combined).unwrap_or_else(|| "unknown".into());
    let major = parse_major(&version_raw);
    if major == 0 {
        return None;
    }
    let vendor = if combined.contains("Temurin") || combined.contains("Adoptium") {
        "Eclipse Temurin"
    } else if combined.contains("Microsoft") {
        "Microsoft OpenJDK"
    } else if combined.contains("Zulu") {
        "Azul Zulu"
    } else if combined.contains("Corretto") {
        "Amazon Corretto"
    } else if combined.contains("GraalVM") {
        "GraalVM"
    } else if combined.contains("OpenJDK") {
        "OpenJDK"
    } else {
        "Oracle Java"
    }
    .to_string();

    Some(JavaRuntime {
        path: javaw_or_java.to_path_buf(),
        major,
        version_raw,
        vendor,
    })
}

pub fn pick_best_java(runtimes: &[JavaRuntime], required_major: u32) -> Option<PathBuf> {
    if runtimes.is_empty() {
        return None;
    }
    // Prefer exact match, then lowest compatible major >= required_major
    // For legacy MC needing Java 8, never jump to Java 21+ unless no Java <= 17 exists
    if let Some(exact) = runtimes.iter().find(|r| r.major == required_major) {
        return Some(exact.path.clone());
    }
    if required_major <= 8 {
        if let Some(compat) = runtimes
            .iter()
            .filter(|r| r.major >= required_major && r.major <= 17)
            .min_by_key(|r| r.major)
        {
            return Some(compat.path.clone());
        }
        return None;
    }
    runtimes
        .iter()
        .filter(|r| r.major >= required_major)
        .min_by_key(|r| r.major)
        .map(|r| r.path.clone())
}

fn extract_quoted(s: &str) -> Option<String> {
    let start = s.find('"')? + 1;
    let end = s[start..].find('"')?;
    Some(s[start..start + end].to_string())
}

fn parse_major(ver: &str) -> u32 {
    let parts: Vec<&str> = ver.split(|c: char| !c.is_ascii_digit()).filter(|p| !p.is_empty()).collect();
    if parts.is_empty() {
        return 0;
    }
    let first: u32 = parts[0].parse().unwrap_or(0);
    if first == 1 && parts.len() >= 2 {
        parts[1].parse().unwrap_or(8)
    } else {
        first
    }
}
