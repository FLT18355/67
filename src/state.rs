// 小抽屉的状态喵~ 两个窗格、弹窗和一点点记忆都放在这里
use crate::fsx::{self, Entry, SortMode};
use crate::theme::{self, Theme};
use ratatui::layout::Rect;
use ratatui::widgets::TableState;
use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const VERSION: &str = "v0.0.0.a1";
pub const BRAND: &str = "67";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Hint {
    Parent,
    Menu,
    Settings,
    Help,
    Quit,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Hit {
    Hint(Hint),
    Parent(usize),
    Row(usize, usize),
    MenuItem(usize),
    SettingsCategory(usize),
    SettingsRow(usize),
    Conflict(usize),
    Confirm(bool),
    CreateMode(bool),
    CompressFormat(usize),
    CompressStart,
    CompressCancel,
    InfoClose,
    InputSubmit,
    InputCancel,
}

pub struct Message {
    pub text: String,
    pub error: bool,
    pub born: Instant,
}

impl Message {
    pub fn ok(text: impl Into<String>) -> Self {
        Self { text: text.into(), error: false, born: Instant::now() }
    }

    pub fn err(text: impl Into<String>) -> Self {
        Self { text: text.into(), error: true, born: Instant::now() }
    }
}

#[derive(Clone)]
pub struct SettingsData {
    pub show_hidden: bool,
    pub theme: usize,
    pub sort: SortMode,
    pub dirs_first: bool,
    pub confirm_delete: bool,
    pub show_meta: bool,
}

impl Default for SettingsData {
    fn default() -> Self {
        Self {
            show_hidden: false,
            theme: 0,
            sort: SortMode::Name,
            dirs_first: true,
            confirm_delete: true,
            show_meta: true,
        }
    }
}

pub struct Pane {
    pub path: PathBuf,
    pub entries: Vec<Entry>,
    pub cursor: usize,
    pub selected: BTreeSet<PathBuf>,
    pub error: Option<String>,
    pub state: TableState,
}

impl Pane {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            entries: Vec::new(),
            cursor: 0,
            selected: BTreeSet::new(),
            error: None,
            state: TableState::default(),
        }
    }

    pub fn reload(&mut self, settings: &SettingsData) {
        let keep = self.current().map(|e| e.path.clone());
        self.selected.retain(|p| fsx::lexists(p));
        match fsx::read_entries(&self.path, settings.show_hidden, settings.dirs_first, settings.sort) {
            Ok(entries) => {
                self.entries = entries;
                self.error = None;
            }
            Err(err) => {
                self.entries.clear();
                self.error = Some(format!("{}: {err}", self.path.display()));
            }
        }
        let index = keep
            .and_then(|path| self.entries.iter().position(|e| e.path == path))
            .unwrap_or(0);
        self.set_cursor(index);
    }

    pub fn set_cursor(&mut self, index: usize) {
        self.cursor = index.min(self.entries.len().saturating_sub(1));
        self.state.select(if self.entries.is_empty() { None } else { Some(self.cursor) });
    }

    pub fn cursor_by(&mut self, delta: isize) {
        if self.entries.is_empty() {
            return;
        }
        let last = self.entries.len() - 1;
        let next = (self.cursor as isize + delta).clamp(0, last as isize);
        self.set_cursor(next as usize);
    }

    pub fn current(&self) -> Option<&Entry> {
        self.entries.get(self.cursor)
    }

    pub fn selected_paths(&self) -> Vec<PathBuf> {
        self.entries.iter().filter(|e| self.selected.contains(&e.path)).map(|e| e.path.clone()).collect()
    }

    pub fn toggle(&mut self) {
        if let Some(entry) = self.current() {
            let path = entry.path.clone();
            if !self.selected.remove(&path) {
                self.selected.insert(path);
            }
        }
        self.cursor_by(1);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    Open,
    SystemOpen,
    Detail,
    Rename,
    Copy,
    Move,
    Delete,
    SelectAll,
    New,
    ExtractHere,
    ExtractOther,
    Compress,
    Parent,
    Refresh,
    Settings,
    Quit,
}

impl MenuAction {
    pub fn label(self) -> &'static str {
        match self {
            Self::Open => "编辑器打开",
            Self::SystemOpen => "系统程序打开",
            Self::Detail => "详细信息",
            Self::Copy => "复制到对面",
            Self::Move => "移动到对面",
            Self::Rename => "重命名",
            Self::Delete => "删除",
            Self::New => "新建文件 / 文件夹",
            Self::ExtractHere => "解压到当前",
            Self::ExtractOther => "解压到对面",
            Self::Compress => "压缩…",
            Self::Parent => "上级目录",
            Self::SelectAll => "全选 / 反选",
            Self::Refresh => "刷新",
            Self::Settings => "设置",
            Self::Quit => "退出 67",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Open => "↵",
            Self::SystemOpen => "x",
            Self::Detail => "i",
            Self::Copy => "c",
            Self::Move => "m",
            Self::Rename => "r",
            Self::Delete => "d",
            Self::New => "n",
            Self::ExtractHere => "e",
            Self::ExtractOther => "E",
            Self::Compress => "z",
            Self::Parent => "h",
            Self::SelectAll => "a",
            Self::Refresh => "F5",
            Self::Settings => "F2",
            Self::Quit => "q",
        }
    }

    pub fn glyph(self) -> &'static str {
        match self {
            Self::Open => "\u{f044}",
            Self::SystemOpen => "\u{f08e}",
            Self::Detail => "\u{f05a}",
            Self::Copy => "\u{f0c5}",
            Self::Move => "\u{f0b6}",
            Self::Rename => "\u{f040}",
            Self::Delete => "\u{f1f8}",
            Self::New => "\u{f067}",
            Self::ExtractHere => "\u{f1c6}",
            Self::ExtractOther => "\u{f410}",
            Self::Compress => "\u{f410}",
            Self::Parent => "\u{f062}",
            Self::SelectAll => "\u{f046}",
            Self::Refresh => "\u{f021}",
            Self::Settings => "\u{f013}",
            Self::Quit => "\u{f011}",
        }
    }
}

pub struct MenuEntry {
    pub action: MenuAction,
    pub enabled: bool,
}

pub struct Menu {
    pub cursor: usize,
    pub entries: Vec<MenuEntry>,
}

impl Menu {
    pub const COLUMNS: usize = 2;

    pub fn rows(&self) -> usize {
        self.entries.len().div_ceil(Self::COLUMNS)
    }

    pub fn row(&self) -> usize {
        self.cursor / Self::COLUMNS
    }

    pub fn column(&self) -> usize {
        self.cursor % Self::COLUMNS
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TransferOp {
    Copy,
    Move,
}

pub struct Conflict {
    pub op: TransferOp,
    pub sources: Vec<PathBuf>,
    pub dest: PathBuf,
    pub cursor: usize,
}

pub const CONFLICT_CHOICES: [(&str, &str); 4] = [
    ("跳过冲突项", "s"),
    ("覆盖旧文件", "o"),
    ("两边都留下", "k"),
    ("取消这次操作", "esc"),
];

pub struct Confirm {
    pub paths: Vec<PathBuf>,
    pub yes: bool,
}

pub enum InputKind {
    Create { dir: bool },
    Rename(PathBuf),
}

pub struct Input {
    pub kind: InputKind,
    pub label: String,
    pub chars: Vec<char>,
    pub cursor: usize,
}

impl Input {
    pub fn new(kind: InputKind, prefill: &str) -> Self {
        let label = match &kind {
            InputKind::Create { .. } => "名称（逗号分隔可以一次建多个）".into(),
            InputKind::Rename(_) => "重命名".into(),
        };
        let chars: Vec<char> = prefill.chars().collect();
        Self { kind, label, cursor: chars.len(), chars }
    }

    pub fn value(&self) -> String {
        self.chars.iter().collect()
    }

    pub fn insert(&mut self, ch: char) {
        self.chars.insert(self.cursor, ch);
        self.cursor += 1;
    }

    pub fn backspace(&mut self) {
        if self.cursor > 0 {
            self.chars.remove(self.cursor - 1);
            self.cursor -= 1;
        }
    }

    pub fn delete(&mut self) {
        if self.cursor < self.chars.len() {
            self.chars.remove(self.cursor);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SettingsFocus {
    Categories,
    Options,
}

#[derive(Clone, Copy)]
pub struct SettingsModal {
    pub category: usize,
    pub option: usize,
    pub focus: SettingsFocus,
}

impl Default for SettingsModal {
    fn default() -> Self {
        Self { category: 0, option: 0, focus: SettingsFocus::Categories }
    }
}

pub struct InfoModal {
    pub path: PathBuf,
    pub scroll: u16,
    pub info: Option<crate::fsx::Info>,
    pub error: Option<String>,
}

pub struct CompressModal {
    pub sources: Vec<PathBuf>,
    pub base: PathBuf,
    pub chars: Vec<char>,
    pub cursor: usize,
    pub format: crate::archive::CompressFormat,
    pub error: Option<String>,
}

pub enum Modal {
    None,
    Menu(Menu),
    Settings(SettingsModal),
    Confirm(Confirm),
    Conflict(Conflict),
    Input(Input),
    Info(InfoModal),
    Compress(CompressModal),
    Help { scroll: u16 },
}

pub struct App {
    pub panes: [Pane; 2],
    pub active: usize,
    pub modal: Modal,
    pub settings: SettingsData,
    pub message: Option<Message>,
    pub quit: bool,
    pub hits: Vec<(Rect, Hit)>,
    pub pane_areas: [Rect; 2],
    pub click: Option<(Instant, usize, usize)>,
    pub config_path: Option<PathBuf>,
    pub editor: Option<PathBuf>,
}

pub const SETTINGS_CATEGORIES: usize = 4;

pub fn settings_option_count(category: usize) -> usize {
    match category {
        0 => 2,
        1 => 3,
        2 => 2,
        _ => 0,
    }
}

impl App {
    pub fn new(left: PathBuf, right: PathBuf) -> Self {
        let settings = load_config();
        let mut panes = [Pane::new(left), Pane::new(right)];
        for pane in &mut panes {
            if !pane.path.is_dir() {
                if let Ok(cwd) = std::env::current_dir() {
                    pane.path = cwd;
                }
            }
            pane.reload(&settings);
        }
        Self {
            panes,
            active: 0,
            modal: Modal::None,
            settings,
            message: Some(Message::ok("m 菜单 · h 上级")),
            quit: false,
            hits: Vec::new(),
            pane_areas: [Rect::default(); 2],
            click: None,
            config_path: config_path(),
            editor: None,
        }
    }

    pub fn theme(&self) -> Theme {
        theme::theme(self.settings.theme)
    }

    pub fn other(&self) -> usize {
        1 - self.active
    }

    pub fn reload_all(&mut self) {
        let settings = self.settings.clone();
        for pane in &mut self.panes {
            pane.reload(&settings);
        }
    }

    pub fn refresh(&mut self, index: usize) {
        let settings = self.settings.clone();
        self.panes[index].reload(&settings);
    }

    pub fn targets(&self) -> Vec<PathBuf> {
        let pane = &self.panes[self.active];
        let selected = pane.selected_paths();
        if !selected.is_empty() {
            selected
        } else {
            pane.current().map(|e| vec![e.path.clone()]).unwrap_or_default()
        }
    }

    pub fn single_target(&self) -> Option<PathBuf> {
        let pane = &self.panes[self.active];
        match pane.selected.len() {
            1 => pane.selected.iter().next().cloned(),
            0 => pane.current().map(|e| e.path.clone()),
            _ => None,
        }
    }

    pub fn set_ok(&mut self, text: impl Into<String>) {
        self.message = Some(Message::ok(text));
    }

    pub fn set_err(&mut self, text: impl Into<String>) {
        self.message = Some(Message::err(text));
    }

    pub fn tick(&mut self) -> bool {
        if self.message.as_ref().is_some_and(|m| m.born.elapsed() > Duration::from_secs(6)) {
            self.message = None;
            return true;
        }
        false
    }

    pub fn save_config(&mut self) {
        let Some(path) = &self.config_path else { return };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let s = &self.settings;
        let text = format!(
            "# 67 · 配置文件\n\n[appearance]\ntheme = {}\nshow_meta = {}\n\n[browse]\nshow_hidden = {}\ndirs_first = {}\nsort = \"{}\"\n\n[actions]\nconfirm_delete = {}\n",
            s.theme,
            s.show_meta,
            s.show_hidden,
            s.dirs_first,
            sort_name(s.sort),
            s.confirm_delete
        );
        if let Ok(mut file) = std::fs::File::create(path) {
            let _ = file.write_all(text.as_bytes());
        }
    }
}

fn sort_name(sort: SortMode) -> &'static str {
    match sort {
        SortMode::Name => "name",
        SortMode::NameDesc => "name_desc",
        SortMode::Size => "size",
        SortMode::Modified => "modified",
    }
}

fn sort_from(id: u8) -> SortMode {
    match id {
        1 => SortMode::NameDesc,
        2 => SortMode::Size,
        3 => SortMode::Modified,
        _ => SortMode::Name,
    }
}

fn config_path() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("XDG_CONFIG_HOME") {
        return Some(PathBuf::from(dir).join("67").join("config.toml"));
    }
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config/67/config.toml"))
}

fn load_config() -> SettingsData {
    let mut data = SettingsData::default();
    let Some(path) = config_path() else { return data };
    let Ok(text) = std::fs::read_to_string(&path).or_else(|_| std::fs::read_to_string(path.with_file_name("config"))) else {
        return data;
    };
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else { continue };
        let key = key.trim();
        let value = value.trim().trim_matches('"');
        match key {
            "theme" => data.theme = value.parse::<usize>().unwrap_or(0) % theme::THEMES.len(),
            "sort" => {
                data.sort = match value.to_ascii_lowercase().as_str() {
                    "name_desc" => SortMode::NameDesc,
                    "size" => SortMode::Size,
                    "modified" | "time" => SortMode::Modified,
                    "name" => SortMode::Name,
                    _ => sort_from(value.parse().unwrap_or(0)),
                };
            }
            "dirs_first" => data.dirs_first = parse_bool(value),
            "show_hidden" | "hidden" => data.show_hidden = parse_bool(value),
            "confirm_delete" | "confirm" => data.confirm_delete = parse_bool(value),
            "show_meta" | "meta" => data.show_meta = parse_bool(value),
            _ => {}
        }
    }
    data
}

fn parse_bool(value: &str) -> bool {
    matches!(value.to_ascii_lowercase().as_str(), "true" | "1" | "yes" | "on")
}

pub fn editor_name() -> String {
    for key in ["VISUAL", "EDITOR"] {
        if let Ok(value) = std::env::var(key) {
            if !value.trim().is_empty() {
                return value;
            }
        }
    }
    "vi".into()
}

pub fn same_dir(a: &Path, b: &Path) -> bool {
    let ca = a.canonicalize();
    let cb = b.canonicalize();
    match (ca, cb) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}
