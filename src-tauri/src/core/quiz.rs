use crate::core::config::tsuru_appdata_dir;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

const CHOICE_JSON: &str = include_str!("../../assets/quiz/questions_choice.json");
const CODE_JSON: &str = include_str!("../../assets/quiz/questions_code.json");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChoiceQuestion {
    pub id: String,
    pub category: String,
    pub stem: String,
    pub options: Vec<String>,
    pub answer: String,
    #[serde(default)]
    pub explanation: String,
    #[serde(default)]
    pub source: String,
}

impl ChoiceQuestion {
    /// Matches WPF `BankService.IsRealSource`: non-empty and not personal/builtin example.
    pub fn is_real_exam(&self) -> bool {
        let s = self.source.trim();
        !s.is_empty() && !s.contains("BUZAI946") && !s.contains("内置示例")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeQuestion {
    pub id: String,
    pub category: String,
    pub stem: String,
    #[serde(default)]
    pub template: String,
    #[serde(default)]
    pub reference: String,
    #[serde(default, alias = "expectedOutput")]
    pub expected_output: String,
    #[serde(default)]
    pub source: String,
}

impl CodeQuestion {
    pub fn is_real_exam(&self) -> bool {
        let s = self.source.trim();
        !s.is_empty() && !s.contains("BUZAI946") && !s.contains("内置示例")
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct QuizProgress {
    pub attempted: u32,
    pub correct: u32,
    pub wrong_ids: HashSet<String>,
    pub mastered_code_ids: HashSet<String>,
    pub category_attempted: HashMap<String, u32>,
    pub category_correct: HashMap<String, u32>,
}

impl QuizProgress {
    pub fn accuracy_pct(&self) -> f32 {
        if self.attempted == 0 {
            0.0
        } else {
            (self.correct as f32 / self.attempted as f32) * 100.0
        }
    }

    pub fn record_choice(&mut self, q: &ChoiceQuestion, ok: bool) {
        self.attempted += 1;
        *self.category_attempted.entry(q.category.clone()).or_insert(0) += 1;
        if ok {
            self.correct += 1;
            *self.category_correct.entry(q.category.clone()).or_insert(0) += 1;
            self.wrong_ids.remove(&q.id);
        } else {
            self.wrong_ids.insert(q.id.clone());
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct QuizBank {
    pub choices: Vec<ChoiceQuestion>,
    pub codes: Vec<CodeQuestion>,
    pub choice_categories: Vec<String>,
    pub code_categories: Vec<String>,
}

impl QuizBank {
    pub fn load() -> Self {
        let choices: Vec<ChoiceQuestion> = serde_json::from_str(CHOICE_JSON).unwrap_or_default();
        let codes: Vec<CodeQuestion> = serde_json::from_str(CODE_JSON).unwrap_or_default();

        let mut c_cats = vec!["全部章节".to_string()];
        for q in &choices {
            if !q.category.is_empty() && !c_cats.contains(&q.category) {
                c_cats.push(q.category.clone());
            }
        }
        let mut p_cats = vec!["全部题型".to_string()];
        for q in &codes {
            if !q.category.is_empty() && !p_cats.contains(&q.category) {
                p_cats.push(q.category.clone());
            }
        }

        Self {
            choices,
            codes,
            choice_categories: c_cats,
            code_categories: p_cats,
        }
    }

    pub fn total_count(&self) -> usize {
        self.choices.len() + self.codes.len()
    }

    pub fn real_exam_count(&self) -> usize {
        self.choices.iter().filter(|q| q.is_real_exam()).count()
            + self.codes.iter().filter(|q| q.is_real_exam()).count()
    }
}

/// Real NCRE Python Level-2 100-Point Mock Exam Paper (1:1 with WPF `ExamService.cs`):
/// 公共基础知识 10×1 + Python 选择 30×1 + 基本操作 3×5 + 简单应用 2×12.5 + 综合应用 1×20 = 100 分, 120 分钟!
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExamPaper {
    pub choices: Vec<ChoiceQuestion>,
    pub codes: Vec<CodeQuestion>,
    pub code_weights: Vec<f32>, // [5, 5, 5, 12.5, 12.5, 20]
    pub choice_answers: HashMap<usize, String>,
    pub code_answers: HashMap<usize, String>,
    pub code_self_rates: HashMap<usize, u8>, // 0 = 不会, 50 = 会一半, 100 = 会做/判题通过
    pub remaining_secs: u32,
    pub current_idx: usize,
    pub submitted: bool,
    pub choice_score: f32,
    pub code_score: f32,
}

impl ExamPaper {
    pub fn generate(bank: &QuizBank) -> Self {
        let seed = chrono::Utc::now().timestamp_millis() as u64;
        let pub_pool: Vec<ChoiceQuestion> = bank
            .choices
            .iter()
            .filter(|q| q.category.contains("公共基础"))
            .cloned()
            .collect();
        let py_pool: Vec<ChoiceQuestion> = bank
            .choices
            .iter()
            .filter(|q| !q.category.contains("公共基础"))
            .cloned()
            .collect();

        let mut choices = pick_pseudo_random(&pub_pool, 10, seed);
        let need_py = 40usize.saturating_sub(choices.len());
        choices.extend(pick_pseudo_random(&py_pool, need_py, seed ^ 0x517C_C1B7_2722_0A95));

        let basic_pool: Vec<CodeQuestion> = bank.codes.iter().filter(|q| q.category.contains("基本")).cloned().collect();
        let simple_pool: Vec<CodeQuestion> = bank.codes.iter().filter(|q| q.category.contains("简单")).cloned().collect();
        let comp_pool: Vec<CodeQuestion> = bank.codes.iter().filter(|q| q.category.contains("综合")).cloned().collect();

        let mut codes = Vec::new();
        let mut weights = Vec::new();
        for q in pick_pseudo_random(if basic_pool.is_empty() { &bank.codes } else { &basic_pool }, 3, seed + 1) {
            codes.push(q);
            weights.push(5.0);
        }
        for q in pick_pseudo_random(if simple_pool.is_empty() { &bank.codes } else { &simple_pool }, 2, seed + 2) {
            codes.push(q);
            weights.push(12.5);
        }
        for q in pick_pseudo_random(if comp_pool.is_empty() { &bank.codes } else { &comp_pool }, 1, seed + 3) {
            codes.push(q);
            weights.push(20.0);
        }

        let mut code_answers = HashMap::new();
        for (i, c) in codes.iter().enumerate() {
            if !c.template.is_empty() {
                code_answers.insert(i, c.template.clone());
            }
        }
        Self {
            choices,
            codes,
            code_weights: weights,
            choice_answers: HashMap::new(),
            code_answers,
            code_self_rates: HashMap::new(),
            remaining_secs: 120 * 60,
            current_idx: 0,
            submitted: false,
            choice_score: 0.0,
            code_score: 0.0,
        }
    }

    pub fn total_questions(&self) -> usize {
        self.choices.len() + self.codes.len()
    }

    pub fn answered_count(&self) -> usize {
        self.choice_answers.len() + self.code_self_rates.len()
    }

    pub fn submit(&mut self, progress: &mut QuizProgress) {
        if self.submitted {
            return;
        }
        let mut c_score = 0.0_f32;
        for (i, q) in self.choices.iter().enumerate() {
            if let Some(picked) = self.choice_answers.get(&i) {
                let ok = picked.eq_ignore_ascii_case(&q.answer);
                if ok { c_score += 1.0; }
                progress.record_choice(q, ok);
            }
        }
        let mut p_score = 0.0_f32;
        for (i, w) in self.code_weights.iter().enumerate() {
            let rate = *self.code_self_rates.get(&i).unwrap_or(&0) as f32 / 100.0;
            p_score += *w * rate;
        }
        self.choice_score = c_score;
        self.code_score = p_score.min(60.0);
        self.submitted = true;
    }

    pub fn total_score(&self) -> f32 {
        self.choice_score + self.code_score
    }

    pub fn formatted_remaining(&self) -> String {
        let mins = self.remaining_secs / 60;
        let secs = self.remaining_secs % 60;
        format!("{:02}:{:02}", mins, secs)
    }
}

fn pick_pseudo_random<T: Clone>(pool: &[T], count: usize, mut state: u64) -> Vec<T> {
    if pool.is_empty() { return Vec::new(); }
    let mut indices: Vec<usize> = (0..pool.len()).collect();
    for i in (1..indices.len()).rev() {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let j = (state as usize) % (i + 1);
        indices.swap(i, j);
    }
    indices.into_iter().take(count.min(pool.len())).map(|i| pool[i].clone()).collect()
}

pub fn progress_path() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(tsuru_appdata_dir)
        .join("TsuruLauncher.Quiz")
        .join("progress.json")
}

pub fn load_progress() -> QuizProgress {
    std::fs::read_to_string(progress_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_progress(p: &QuizProgress) {
    let path = progress_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(p) {
        let _ = std::fs::write(path, json);
    }
}

/// Backs up progress file before clearing (1:1 with WPF `ProgressService.ResetWithBackup`).
pub fn reset_progress_with_backup() -> Option<PathBuf> {
    let path = progress_path();
    if path.is_file() {
        let ts = chrono::Local::now().format("%Y%m%d-%H%M%S");
        let backup = path.with_file_name(format!("progress.backup-{}.json", ts));
        let _ = std::fs::copy(&path, &backup);
        let _ = std::fs::remove_file(&path);
        return Some(backup);
    }
    None
}

#[derive(Debug, Clone, Serialize)]
pub struct PythonRunResult {
    pub ok: bool,
    pub stdout: String,
    pub stderr: String,
    pub python_cmd: String,
    pub matched_expected: Option<bool>,
}

/// Detects local Python 3 interpreter once per session (cached via `OnceLock`).
pub fn detect_python_exe() -> Option<String> {
    static CACHED: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    CACHED
        .get_or_init(|| {
            let mut cands: Vec<String> = vec!["python".into(), "py".into(), "python3".into()];
            if let Some(local) = dirs::data_local_dir() {
                for v in ["Python313", "Python312", "Python311", "Python310", "Python39"] {
                    let p = local.join("Programs").join("Python").join(v).join("python.exe");
                    if p.is_file() {
                        cands.push(p.to_string_lossy().to_string());
                    }
                }
            }
            for v in ["Python313", "Python312", "Python311", "Python310"] {
                let p = PathBuf::from(format!(r"C:\{}\python.exe", v));
                if p.is_file() {
                    cands.push(p.to_string_lossy().to_string());
                }
            }
            for cmd in cands {
                let mut c = std::process::Command::new(&cmd);
                c.arg("--version");
                #[cfg(windows)]
                {
                    use std::os::windows::process::CommandExt;
                    c.creation_flags(0x0800_0000);
                }
                if let Ok(out) = c.output() {
                    if out.status.success() {
                        return Some(cmd);
                    }
                }
            }
            None
        })
        .clone()
}

/// Runs Python code locally with `input(` empty-stdin pre-check + normalized `expected_output` auto-grading!
pub async fn run_python_code(code: &str, stdin_text: &str, expected_output: &str) -> PythonRunResult {
    if code.contains("input(") && stdin_text.trim().is_empty() {
        return PythonRunResult {
            ok: false,
            stdout: String::new(),
            stderr: "检测到代码包含 input()，但下方「程序输入 stdin」为空，请先填写测试输入数据再运行！".into(),
            python_cmd: String::new(),
            matched_expected: None,
        };
    }

    let temp_file = std::env::temp_dir().join(format!(
        "tsuru_quiz_{}.py",
        chrono::Utc::now().timestamp_millis()
    ));
    if let Err(e) = tokio::fs::write(&temp_file, code.as_bytes()).await {
        return PythonRunResult {
            ok: false,
            stdout: String::new(),
            stderr: format!("无法写入临时脚本: {}", e),
            python_cmd: String::new(),
            matched_expected: None,
        };
    }

    let mut candidates: Vec<String> = Vec::new();
    if let Some(detected) = detect_python_exe() {
        candidates.push(detected);
    }
    for c in ["py", "python3", "python"] {
        if !candidates.iter().any(|x| x.eq_ignore_ascii_case(c)) {
            candidates.push(c.into());
        }
    }
    if let Some(local) = dirs::data_local_dir() {
        for v in ["Python313", "Python312", "Python311", "Python310", "Python39"] {
            let p = local.join("Programs").join("Python").join(v).join("python.exe");
            if p.is_file() {
                let s = p.to_string_lossy().to_string();
                if !candidates.contains(&s) { candidates.push(s); }
            }
        }
    }

    for exe in &candidates {
        let mut cmd = Command::new(exe);
        cmd.arg("-X")
            .arg("utf8")
            .arg(&temp_file)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .kill_on_drop(true);
        #[cfg(windows)]
        cmd.creation_flags(0x0800_0000);
        if let Ok(mut child) = cmd.spawn() {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(stdin_text.as_bytes()).await;
            }
            let out = tokio::time::timeout(
                std::time::Duration::from_secs(8),
                child.wait_with_output(),
            )
            .await;
            let _ = tokio::fs::remove_file(&temp_file).await;
            return match out {
                Ok(Ok(o)) => {
                    let stdout = String::from_utf8_lossy(&o.stdout).to_string();
                    let stderr = String::from_utf8_lossy(&o.stderr).to_string();
                    let ok = o.status.success();
                    let matched_expected = if ok && !expected_output.trim().is_empty() {
                        Some(normalize_out(&stdout) == normalize_out(expected_output))
                    } else {
                        None
                    };
                    PythonRunResult {
                        ok,
                        stdout,
                        stderr,
                        python_cmd: exe.clone(),
                        matched_expected,
                    }
                }
                Ok(Err(e)) => PythonRunResult {
                    ok: false,
                    stdout: String::new(),
                    stderr: format!("运行失败: {}", e),
                    python_cmd: exe.clone(),
                    matched_expected: None,
                },
                Err(_) => PythonRunResult {
                    ok: false,
                    stdout: String::new(),
                    stderr: "执行超时（已限制 8 秒，请检查死循环或补充 input() 输入）".into(),
                    python_cmd: exe.clone(),
                    matched_expected: None,
                },
            };
        }
    }

    let _ = tokio::fs::remove_file(&temp_file).await;
    PythonRunResult {
        ok: false,
        stdout: String::new(),
        stderr: "未在本机找到 Python 3 解释器（请安装 Python 并勾选 Add to PATH）".into(),
        python_cmd: String::new(),
        matched_expected: None,
    }
}

fn normalize_out(s: &str) -> String {
    s.lines().map(|l| l.trim_end()).collect::<Vec<_>>().join("\n").trim().to_string()
}
