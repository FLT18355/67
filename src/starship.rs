// 星星小船坞喵~ 借本机 starship 的输出，把顶部换成一整条状态栏
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Span;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// 顶栏小助手：后台跑一次 starship，主线程只拿解析好的彩色小段子喵~
pub struct Bar {
    tx: std::sync::mpsc::Sender<PathBuf>,
    rx: std::sync::mpsc::Receiver<(PathBuf, Vec<Span<'static>>)>,
    spans: Vec<Span<'static>>,
    path: Option<PathBuf>,
    asked: Option<Instant>,
    pending: bool,
    /// 机器上没装 starship 或者它跑不起来的时候记个账，别一直空转喵~
    failed: bool,
}

/// 多久自己去问一次 starship，时间模块才不会停住喵~
const REFRESH: Duration = Duration::from_secs(3);

impl Bar {
    pub fn new() -> Self {
        let (tx, job_rx) = std::sync::mpsc::channel::<PathBuf>();
        let (done_tx, rx) = std::sync::mpsc::channel::<(PathBuf, Vec<Span<'static>>)>();
        std::thread::spawn(move || {
            while let Ok(mut dir) = job_rx.recv() {
                // 连着翻目录只跑最后一趟，别排队堵住喵~
                while let Ok(next) = job_rx.try_recv() {
                    dir = next;
                }
                let spans = snapshot(&dir);
                if done_tx.send((dir, spans)).is_err() {
                    break;
                }
            }
        });
        Self { tx, rx, spans: Vec::new(), path: None, asked: None, pending: false, failed: false }
    }

    /// 该问的时候问一句；同一条目录三秒内不重复跑喵~
    pub fn ensure(&mut self, dir: &Path) {
        if self.failed {
            return;
        }
        let fresh = self.asked.is_some_and(|at| at.elapsed() < REFRESH);
        if self.pending && fresh {
            return;
        }
        if self.path.as_deref() == Some(dir) && fresh {
            return;
        }
        self.pending = true;
        self.asked = Some(Instant::now());
        let _ = self.tx.send(dir.to_path_buf());
    }

    /// 后台交作业啦，收下来顺手告诉界面要不要重画喵~
    pub fn poll(&mut self) -> bool {
        let mut changed = false;
        while let Ok((dir, spans)) = self.rx.try_recv() {
            self.pending = false;
            if spans.is_empty() {
                // 空的就说明 starship 不在或者输出怪怪的，退回自己的小招牌喵~
                self.failed = true;
                continue;
            }
            // 内容一模一样就不用惊动界面啦喵~
            if self.spans != spans || self.path.as_deref() != Some(dir.as_path()) {
                self.spans = spans;
                self.path = Some(dir);
                changed = true;
            }
        }
        changed
    }

    pub fn spans(&self) -> &[Span<'static>] {
        &self.spans
    }

    pub fn failed(&self) -> bool {
        self.failed
    }

    pub fn clear(&mut self) {
        self.spans.clear();
        self.path = None;
        self.asked = None;
        self.failed = false;
    }
}

impl Default for Bar {
    fn default() -> Self {
        Self::new()
    }
}

/// 真去敲一敲 starship，把彩色输出拆成一行小段子喵~
fn snapshot(dir: &Path) -> Vec<Span<'static>> {
    let output = std::process::Command::new("starship")
        .arg("prompt")
        .arg("--status")
        .arg("0")
        .current_dir(dir)
        // starship 认 PWD 这个环境变量，帮它换成当前窗格喵~
        .env("PWD", dir)
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output();
    let Ok(output) = output else { return Vec::new() };
    if !output.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&output.stdout);
    // 挑第一条有内容的行，$line_break 之后的小尖尖就不要啦喵~
    let line = text
        .split('\n')
        .map(strip_controls)
        .find(|line| !line.trim().is_empty())
        .unwrap_or_default();
    parse_ansi(&line)
}

fn strip_controls(line: &str) -> String {
    // 只留 SGR（颜色那些），光标移动之类的一律丢掉喵~
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '\x1b' {
            out.push(ch);
            continue;
        }
        match chars.peek() {
            Some('[') => {
                let mut seq = String::from("\x1b[");
                chars.next();
                for inner in chars.by_ref() {
                    seq.push(inner);
                    if inner.is_ascii_alphabetic() {
                        break;
                    }
                }
                if seq.ends_with('m') {
                    out.push_str(&seq);
                }
            }
            Some(']') => {
                // OSC 标题之类，一路吃到 BEL 或 ST 喵~
                chars.next();
                while let Some(inner) = chars.next() {
                    if inner == '\x07' {
                        break;
                    }
                    if inner == '\x1b' && chars.peek() == Some(&'\\') {
                        chars.next();
                        break;
                    }
                }
            }
            _ => {
                chars.next();
            }
        }
    }
    out.trim_end_matches('\x1b').to_string()
}

/// 把带 SGR 的一行拆成 Span，颜色、粗体、斜体、下划线都尽量留住喵~
pub fn parse_ansi(line: &str) -> Vec<Span<'static>> {
    let mut spans: Vec<Span<'static>> = Vec::new();
    let mut style = Style::new();
    let mut buf = String::new();
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '\x1b' {
            buf.push(ch);
            continue;
        }
        if chars.peek() != Some(&'[') {
            continue;
        }
        chars.next();
        let mut params = String::new();
        let mut cmd = None;
        for inner in chars.by_ref() {
            if inner.is_ascii_alphabetic() {
                cmd = Some(inner);
                break;
            }
            params.push(inner);
        }
        if cmd == Some('m') {
            if !buf.is_empty() {
                spans.push(Span::styled(std::mem::take(&mut buf), style));
            }
            style = apply_sgr(style, &params);
        }
    }
    if !buf.is_empty() {
        spans.push(Span::styled(buf, style));
    }
    spans
}

fn apply_sgr(mut style: Style, params: &str) -> Style {
    if params.is_empty() || params == "0" {
        return Style::new();
    }
    let codes: Vec<u32> = params
        .split(';')
        .filter_map(|part| part.trim().parse::<u32>().ok())
        .collect();
    let mut index = 0;
    while index < codes.len() {
        let code = codes[index];
        match code {
            0 => style = Style::new(),
            1 => style = style.add_modifier(Modifier::BOLD),
            2 => style = style.add_modifier(Modifier::DIM),
            3 => style = style.add_modifier(Modifier::ITALIC),
            4 => style = style.add_modifier(Modifier::UNDERLINED),
            5 => style = style.add_modifier(Modifier::SLOW_BLINK),
            7 => style = style.add_modifier(Modifier::REVERSED),
            9 => style = style.add_modifier(Modifier::CROSSED_OUT),
            22 => style = style.remove_modifier(Modifier::BOLD | Modifier::DIM),
            23 => style = style.remove_modifier(Modifier::ITALIC),
            24 => style = style.remove_modifier(Modifier::UNDERLINED),
            25 => style = style.remove_modifier(Modifier::SLOW_BLINK),
            27 => style = style.remove_modifier(Modifier::REVERSED),
            29 => style = style.remove_modifier(Modifier::CROSSED_OUT),
            30..=37 => style = style.fg(basic(code - 30)),
            39 => style = style.fg(Color::Reset),
            40..=47 => style = style.bg(basic(code - 40)),
            49 => style = style.bg(Color::Reset),
            90..=97 => style = style.fg(bright(code - 90)),
            100..=107 => style = style.bg(bright(code - 100)),
            38 | 48 => {
                let (color, used) = extended(&codes[index + 1..]);
                index += used;
                if let Some(color) = color {
                    style = if code == 38 { style.fg(color) } else { style.bg(color) };
                }
            }
            _ => {}
        }
        index += 1;
    }
    style
}

/// 38/48 后面的颜色，支持 2;r;g;b 和 5;n 两种写法喵~
fn extended(rest: &[u32]) -> (Option<Color>, usize) {
    match rest.first() {
        Some(2) if rest.len() >= 4 => {
            let (r, g, b) = (rest[1] as u8, rest[2] as u8, rest[3] as u8);
            (Some(Color::Rgb(r, g, b)), 4)
        }
        Some(5) if rest.len() >= 2 => (Some(Color::Indexed(rest[1] as u8)), 2),
        _ => (None, 0),
    }
}

fn basic(index: u32) -> Color {
    const TABLE: [Color; 8] = [
        Color::Black,
        Color::Red,
        Color::Green,
        Color::Yellow,
        Color::Blue,
        Color::Magenta,
        Color::Cyan,
        Color::Gray,
    ];
    TABLE[index as usize % 8]
}

fn bright(index: u32) -> Color {
    const TABLE: [Color; 8] = [
        Color::DarkGray,
        Color::LightRed,
        Color::LightGreen,
        Color::LightYellow,
        Color::LightBlue,
        Color::LightMagenta,
        Color::LightCyan,
        Color::White,
    ];
    TABLE[index as usize % 8]
}
