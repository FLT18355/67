// 小抽屉的状态喵~ 两个窗格、弹窗和一点点记忆都放在这里
use crate::fsx::{self, Entry, SortMode};
use crate::theme::{self, Theme};
use ratatui::layout::Rect;
use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const VERSION: &str = "v0.0.0-a3";
pub const BRAND: &str = "67";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Hint {
    Search,
    Bookmarks,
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
    SearchRow(usize),
    SearchScope(bool),
    Bookmark(usize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GraphicsMode {
    Kitty,
    Chafa,
}

impl GraphicsMode {
    pub const ALL: [Self; 2] = [Self::Kitty, Self::Chafa];

    pub fn label(self) -> &'static str {
        match self {
            Self::Kitty => "Kitty",
            Self::Chafa => "Chafa",
        }
    }

    pub fn toggle(self, delta: isize) -> Self {
        let index = Self::ALL.iter().position(|mode| *mode == self).unwrap_or(0) as isize;
        Self::ALL[(index + delta).rem_euclid(Self::ALL.len() as isize) as usize]
    }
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
pub struct Bookmark {
    pub path: PathBuf,
    pub category: String,
}

pub const DEFAULT_BOOKMARK_CATEGORY: &str = "默认";

pub fn bookmark_filter(bookmarks: &[Bookmark], query: &str) -> Vec<usize> {
    let needle = query.to_lowercase();
    let mut indices: Vec<usize> = bookmarks
        .iter()
        .enumerate()
        .filter(|(_, bookmark)| {
            needle.is_empty()
                || bookmark.path.to_string_lossy().to_lowercase().contains(&needle)
                || bookmark.category.to_lowercase().contains(&needle)
        })
        .map(|(index, _)| index)
        .collect();
    indices.sort_by(|left, right| {
        let a = &bookmarks[*left];
        let b = &bookmarks[*right];
        a.category
            .to_lowercase()
            .cmp(&b.category.to_lowercase())
            .then_with(|| a.path.cmp(&b.path))
    });
    indices
}

#[derive(Clone)]
pub struct SettingsData {
    pub show_hidden: bool,
    pub theme: usize,
    pub sort: SortMode,
    pub dirs_first: bool,
    pub confirm_delete: bool,
    pub show_meta: bool,
    pub graphics: GraphicsMode,
    pub icons: fsx::IconRules,
    pub bookmarks: Vec<Bookmark>,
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
            graphics: GraphicsMode::Kitty,
            icons: fsx::IconRules::default(),
            bookmarks: Vec::new(),
        }
    }
}

pub struct ArchiveView {
    pub origin: PathBuf,
    pub root: PathBuf,
}

pub struct Pane {
    pub path: PathBuf,
    pub entries: Vec<Entry>,
    pub cursor: usize,
    pub selected: BTreeSet<PathBuf>,
    pub error: Option<String>,
    pub offset: usize,
    pub archive: Option<ArchiveView>,
    pub git: Option<fsx::GitStatus>,
}

impl Pane {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            entries: Vec::new(),
            cursor: 0,
            selected: BTreeSet::new(),
            error: None,
            offset: 0,
            archive: None,
            git: None,
        }
    }

    pub fn display_path(&self) -> String {
        match &self.archive {
            Some(view) => {
                let mut text = crate::ui::pretty_path(&view.origin);
                if let Ok(rest) = self.path.strip_prefix(&view.root) {
                    if !rest.as_os_str().is_empty() {
                        text.push_str(" › ");
                        text.push_str(&rest.display().to_string());
                    }
                }
                text
            }
            None => crate::ui::pretty_path(&self.path),
        }
    }

    pub fn reload(&mut self, settings: &SettingsData) {
        let keep = self.current().map(|e| e.path.clone());
        self.selected.retain(|p| fsx::lexists(p));
        match fsx::read_entries(
            &self.path,
            settings.show_hidden,
            settings.dirs_first,
            settings.sort,
            &settings.icons,
        ) {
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
        let git = if self.archive.is_none() { fsx::git_status(&self.path) } else { None };
        for entry in &mut self.entries {
            entry.git = git.as_ref().and_then(|status| {
                status
                    .files
                    .iter()
                    .find(|file| file.abs == entry.path)
                    .map(|file| file.code.clone())
                    .or_else(|| {
                        entry.is_dir.then(|| {
                            status.files.iter().any(|file| file.abs.starts_with(&entry.path)).then(|| "•".to_string())
                        })?
                    })
            });
        }
        self.git = git;
    }

    pub fn set_cursor(&mut self, index: usize) {
        self.cursor = index.min(self.entries.len().saturating_sub(1));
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
    View,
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
    Bookmarks,
    BookmarkAdd,
    Chmod,
    Refresh,
    Settings,
    Quit,
}

impl MenuAction {
    pub fn label(self) -> &'static str {
        match self {
            Self::Open => "编辑器打开",
            Self::View => "全屏看图",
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
            Self::Bookmarks => "书签",
            Self::BookmarkAdd => "收藏当前目录",
            Self::Chmod => "权限编辑",
            Self::SelectAll => "全选 / 反选",
            Self::Refresh => "刷新",
            Self::Settings => "设置",
            Self::Quit => "退出 67",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Open => "↵",
            Self::View => "v",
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
            Self::Bookmarks => "b",
            Self::BookmarkAdd => "B",
            Self::Chmod => "p",
            Self::SelectAll => "a",
            Self::Refresh => "F5",
            Self::Settings => "F2",
            Self::Quit => "q",
        }
    }

    pub fn glyph(self) -> &'static str {
        match self {
            Self::Open => "\u{f044}",
            Self::View => "\u{f03e}",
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
            Self::Bookmarks => "\u{f02e}",
            Self::BookmarkAdd => "\u{f02e}",
            Self::Chmod => "\u{f023}",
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
    BookmarkCategory { index: usize },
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
            InputKind::BookmarkCategory { .. } => "书签分类（留空就是默认）".into(),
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

pub struct MultiInfoModal {
    pub paths: Vec<PathBuf>,
    pub scroll: u16,
    pub summary: fsx::Summary,
}

pub struct BookmarksModal {
    pub chars: Vec<char>,
    pub cursor: usize,
    pub selected: usize,
}

pub struct ChmodModal {
    pub paths: Vec<PathBuf>,
    pub mode: u32,
    pub cursor: usize,
    pub recursive: bool,
}

pub struct SearchModal {
    pub base: PathBuf,
    pub label: String,
    pub chars: Vec<char>,
    pub cursor: usize,
    pub results: Vec<PathBuf>,
    pub selected: usize,
    pub offset: usize,
    pub truncated: bool,
    pub recursive: bool,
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
    Search(SearchModal),
    MultiInfo(MultiInfoModal),
    Bookmarks(BookmarksModal),
    Chmod(ChmodModal),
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
    pub viewer: Option<PathBuf>,
    pub bookmark_category: String,
}

pub const SETTINGS_CATEGORIES: usize = 4;

pub fn settings_option_count(category: usize) -> usize {
    match category {
        0 => 3,
        1 => 3,
        2 => 2,
        _ => 0,
    }
}

impl Drop for App {
    fn drop(&mut self) {
        for pane in &mut self.panes {
            if let Some(view) = pane.archive.take() {
                let _ = std::fs::remove_dir_all(&view.root);
            }
        }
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
            message: Some(Message::ok("/ 搜索 · m 菜单")),
            quit: false,
            hits: Vec::new(),
            pane_areas: [Rect::default(); 2],
            click: None,
            config_path: config_path(),
            editor: None,
            viewer: None,
            bookmark_category: DEFAULT_BOOKMARK_CATEGORY.into(),
        }
    }

    pub fn theme(&self) -> Theme {
        theme::theme(self.settings.theme)
    }

    pub fn other(&self) -> usize {
        1 - self.active
    }

    pub fn exit_dir(&self) -> PathBuf {
        let pane = &self.panes[self.active];
        match &pane.archive {
            Some(view) => view.origin.parent().map(Path::to_path_buf).unwrap_or_else(|| pane.path.clone()),
            None => pane.path.clone(),
        }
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
        let mut text = format!(
            "# 67 · 配置文件\n\n[appearance]\ntheme = {}\nshow_meta = {}\ngraphics = \"{}\"\n\n[browse]\nshow_hidden = {}\ndirs_first = {}\nsort = \"{}\"\n\n[actions]\nconfirm_delete = {}\n",
            s.theme,
            s.show_meta,
            s.graphics.label().to_lowercase(),
            s.show_hidden,
            s.dirs_first,
            sort_name(s.sort),
            s.confirm_delete
        );
        text.push_str("\n[icons]\n");
        for (ext, icon) in &s.icons.extensions {
            text.push_str(&format!("\"*.{ext}\" = \"{}\"\n", escape_icon(icon)));
        }
        for (name, icon) in &s.icons.files {
            text.push_str(&format!("\"{name}\" = \"{}\"\n", escape_icon(icon)));
        }
        for (name, icon) in &s.icons.dirs {
            text.push_str(&format!("\"{name}/\" = \"{}\"\n", escape_icon(icon)));
        }
        if s.bookmarks.is_empty() {
            text.push_str("\n[bookmarks]\n");
        }
        let mut categories: Vec<&str> = Vec::new();
        for bookmark in &s.bookmarks {
            if !categories.contains(&bookmark.category.as_str()) {
                categories.push(&bookmark.category);
            }
        }
        for category in categories {
            text.push_str(&format!("\n[bookmarks.\"{}\"]\n", escape_icon(category)));
            for (index, bookmark) in s.bookmarks.iter().filter(|b| b.category == category).enumerate() {
                text.push_str(&format!(
                    "{} = \"{}\"\n",
                    index + 1,
                    escape_icon(&bookmark.path.to_string_lossy())
                ));
            }
        }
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
    let mut section = String::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].trim().to_ascii_lowercase();
            continue;
        }
        let Some((key, value)) = line.split_once('=') else { continue };
        let key = key.trim();
        let value = value.trim().trim_matches('"');
        if section == "icons" {
            let key = key.trim_matches('"').trim();
            let icon = decode_icon(value);
            if !icon.is_empty() {
                if let Some(dir) = key.strip_suffix('/') {
                    data.icons.dirs.push((dir.to_lowercase(), icon));
                } else if let Some(ext) = key.strip_prefix("*.") {
                    data.icons.extensions.push((ext.to_lowercase(), icon));
                } else if !key.is_empty() {
                    data.icons.files.push((key.to_lowercase(), icon));
                }
            }
            continue;
        }
        if section == "bookmarks" || section.starts_with("bookmarks.") {
            let path = decode_icon(value);
            let category = if section == "bookmarks" {
                DEFAULT_BOOKMARK_CATEGORY.to_string()
            } else {
                let name = section["bookmarks.".len()..].trim().trim_matches('"');
                let name = decode_icon(name);
                if name.is_empty() { DEFAULT_BOOKMARK_CATEGORY.to_string() } else { name }
            };
            if !path.is_empty() && !data.bookmarks.iter().any(|item| item.path == Path::new(&path)) {
                data.bookmarks.push(Bookmark { path: PathBuf::from(path), category });
            }
            continue;
        }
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
            "graphics" | "protocol" => {
                data.graphics = if value.eq_ignore_ascii_case("chafa") {
                    GraphicsMode::Chafa
                } else {
                    GraphicsMode::Kitty
                };
            }
            _ => {}
        }
    }
    data
}

fn parse_bool(value: &str) -> bool {
    matches!(value.to_ascii_lowercase().as_str(), "true" | "1" | "yes" | "on")
}

fn escape_icon(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

fn decode_icon(raw: &str) -> String {
    let mut out = String::new();
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        match chars.peek().copied() {
            Some('u') => {
                chars.next();
                if chars.peek() == Some(&'{') {
                    chars.next();
                    let mut hex = String::new();
                    for inner in chars.by_ref() {
                        if inner == '}' {
                            break;
                        }
                        hex.push(inner);
                    }
                    if let Ok(code) = u32::from_str_radix(&hex, 16) {
                        if let Some(icon) = char::from_u32(code) {
                            out.push(icon);
                        }
                    }
                }
            }
            Some('\\') => {
                chars.next();
                out.push('\\');
            }
            Some('"') => {
                chars.next();
                out.push('"');
            }
            Some('n') => {
                chars.next();
                out.push('\n');
            }
            Some('t') => {
                chars.next();
                out.push('\t');
            }
            _ => out.push('\\'),
        }
    }
    out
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
