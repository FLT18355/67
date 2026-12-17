// 小抽屉的状态喵~ 两个窗格、弹窗和一点点记忆都放在这里
use crate::fsx::{self, Entry, SortMode};
use crate::theme::{self, Theme};
use ratatui::layout::Rect;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const VERSION: &str = "v0.0.0-a4";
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
    HelpCategory(usize),
    SettingsRow(usize),
    Conflict(usize),
    Confirm(bool),
    CreateMode(bool),
    BatchApply,
    BatchCancel,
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
    /// 顶栏借 starship 漂漂亮亮地显示，默认关着喵~
    pub starship: bool,
    /// 窗格标题的分支和列表里的 git 小标记，默认也关着喵~
    pub git_status: bool,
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
            starship: false,
            git_status: false,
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
    /// 上回算出来的 git 小标记，异步结果回来才更新喵~
    pub git_marks: fsx::GitMarks,
    pub git_root: Option<PathBuf>,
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
            git_marks: fsx::GitMarks::default(),
            git_root: None,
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
        // git 状态改成后台去问，进来先秒开，标记一会儿自己补上喵~
        let root = if settings.git_status && self.archive.is_none() {
            fsx::git_root(&self.path)
        } else {
            None
        };
        if root != self.git_root {
            self.git_root = root;
            self.git = None;
            self.git_marks = fsx::GitMarks::default();
        }
        self.apply_git_marks();
    }

    pub fn apply_git_marks(&mut self) {
        let marks = &self.git_marks;
        for entry in &mut self.entries {
            entry.git = marks.code_for(entry);
        }
    }

    pub fn set_git(&mut self, root: Option<PathBuf>, status: Option<fsx::GitStatus>) {
        self.git_root = root;
        self.git_marks = match (&status, &self.git_root) {
            (Some(status), Some(root)) => fsx::GitMarks::build(root, status),
            _ => fsx::GitMarks::default(),
        };
        self.git = status;
        self.apply_git_marks();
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
    BatchRename,
    Copy,
    Move,
    Delete,
    SelectAll,
    New,
    ExtractHere,
    ExtractOther,
    Compress,
    Convert,
    Bookmarks,
    BookmarkAdd,
    Chmod,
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
            Self::BatchRename => "批量重命名…",
            Self::Delete => "删除",
            Self::New => "新建文件 / 文件夹",
            Self::ExtractHere => "解压到当前",
            Self::ExtractOther => "解压到对面",
            Self::Compress => "压缩…",
            Self::Convert => "转音频格式…",
            Self::Bookmarks => "书签",
            Self::BookmarkAdd => "收藏当前目录",
            Self::Chmod => "权限编辑",
            Self::SelectAll => "全选 / 反选",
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
            Self::BatchRename => "R",
            Self::Delete => "d",
            Self::New => "n",
            Self::ExtractHere => "e",
            Self::ExtractOther => "E",
            Self::Compress => "z",
            Self::Convert => "A",
            Self::Bookmarks => "b",
            Self::BookmarkAdd => "B",
            Self::Chmod => "p",
            Self::SelectAll => "a",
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
            Self::BatchRename => "\u{f0c5}",
            Self::Delete => "\u{f1f8}",
            Self::New => "\u{f067}",
            Self::ExtractHere => "\u{f1c6}",
            Self::ExtractOther => "\u{f410}",
            Self::Compress => "\u{f410}",
            Self::Convert => "\u{f001}",
            Self::Bookmarks => "\u{f02e}",
            Self::BookmarkAdd => "\u{f02e}",
            Self::Chmod => "\u{f023}",
            Self::SelectAll => "\u{f046}",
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
    // 一次最多显示十行两列，也就是二十个小按钮喵~
    pub const VISIBLE_ROWS: usize = 10;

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

#[derive(Clone)]
pub struct Conflict {
    pub op: TransferOp,
    pub sources: Vec<PathBuf>,
    pub dest: PathBuf,
    pub cursor: usize,
}

pub const CONFLICT_CHOICES: [(&str, &str); 5] = [
    ("跳过冲突项", "s"),
    ("覆盖旧文件（文件夹会合并）", "o"),
    ("两边都留下（自动加 (1)）", "k"),
    ("改名后再放", "n"),
    ("取消这次操作", "esc"),
];

pub struct Confirm {
    pub paths: Vec<PathBuf>,
    pub yes: bool,
}

pub enum InputKind {
    Create { dir: bool },
    Rename(PathBuf),
    TransferRename { conflict: Conflict, src: PathBuf },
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
            InputKind::TransferRename { .. } => "新名字（改好后会接着放过去喵）".into(),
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

// 音频转换小窗口喵~ 选格式、看输出，Enter 开工
pub struct ConvertModal {
    pub sources: Vec<PathBuf>,
    pub base: PathBuf,
    pub format: usize,
    pub error: Option<String>,
}

pub struct MultiInfoModal {
    pub paths: Vec<PathBuf>,
    pub scroll: u16,
    pub summary: fsx::Summary,
    /// 统计还在后台跑的时候先挂个牌子喵~
    pub pending: bool,
}

pub struct BookmarksModal {
    pub chars: Vec<char>,
    pub cursor: usize,
    pub selected: usize,
}

// 全屏帮助页喵~ 左边一列分类，右边把键位摊开
#[derive(Clone, Copy)]
pub struct HelpModal {
    pub category: usize,
    pub scroll: u16,
}

impl Default for HelpModal {
    fn default() -> Self {
        Self { category: 0, scroll: 0 }
    }
}

pub const HELP_CATEGORIES: usize = 7;

// 批量重命名的小窗口喵~ 上面写模式，下面看预览
pub struct BatchModal {
    pub paths: Vec<PathBuf>,
    pub is_dir: bool,
    pub chars: Vec<char>,
    pub cursor: usize,
    /// (旧名字, 新名字) 的预览，改动模式就重算一次喵~
    pub preview: Vec<(String, String)>,
    pub error: Option<String>,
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
    /// 递归搜索丢给后台跑了，这个小旗子亮着就是在数喵~
    pub pending: bool,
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
    Convert(ConvertModal),
    Search(SearchModal),
    MultiInfo(MultiInfoModal),
    Bookmarks(BookmarksModal),
    Chmod(ChmodModal),
    Batch(BatchModal),
    Help(HelpModal),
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
    /// 文件夹大小的小账本喵~ 后台慢慢数，界面先用「…」占位
    pub dir_sizes: DirSizes,
    /// starship 顶栏，开启后由后台小助手去问喵~
    pub starship: crate::starship::Bar,
    /// 递归搜索也交给后台，敲字不会卡卡的喵~
    search_tx: std::sync::mpsc::Sender<SearchRequest>,
    search_rx: std::sync::mpsc::Receiver<SearchAnswer>,
    search_seq: u64,
    /// git 状态在后台排队问，主线程只管收答案喵~
    git_tx: std::sync::mpsc::Sender<(usize, u64, PathBuf)>,
    git_rx: std::sync::mpsc::Receiver<(usize, u64, PathBuf, Option<fsx::GitStatus>)>,
    git_seq: [u64; 2],
    /// 正在跑 ffmpeg 的小任务
    pub pending_convert: Option<std::sync::mpsc::Receiver<crate::media::ConvertReport>>,
    pub converting: bool,
    /// 攒着等空闲才写的配置喵~
    pending_config: Option<(PathBuf, String)>,
    /// 多选详情在后台慢慢数喵~
    pub pending_summary: Option<std::sync::mpsc::Receiver<fsx::Summary>>,
}

pub const SETTINGS_CATEGORIES: usize = 4;

/// 递给搜索小助手的活儿喵~
struct SearchRequest {
    seq: u64,
    base: PathBuf,
    query: String,
    show_hidden: bool,
}

struct SearchAnswer {
    seq: u64,
    results: Vec<PathBuf>,
    truncated: bool,
}

/// 文件夹大小的小账本喵~ 一个后台小助手专门替界面跑腿数数
pub struct DirSizes {
    tx: std::sync::mpsc::Sender<PathBuf>,
    rx: std::sync::mpsc::Receiver<(PathBuf, Option<u64>)>,
    cache: std::collections::HashMap<PathBuf, Option<u64>>,
    inflight: std::collections::HashSet<PathBuf>,
}

impl DirSizes {
    pub fn new() -> Self {
        let (tx, task_rx) = std::sync::mpsc::channel::<PathBuf>();
        let (done_tx, rx) = std::sync::mpsc::channel::<(PathBuf, Option<u64>)>();
        std::thread::spawn(move || {
            // 一个一个慢慢数，别抢主线程的口粮喵~
            while let Ok(path) = task_rx.recv() {
                let size = fsx::dir_size(&path);
                if done_tx.send((path, size)).is_err() {
                    break;
                }
            }
        });
        Self {
            tx,
            rx,
            cache: std::collections::HashMap::new(),
            inflight: std::collections::HashSet::new(),
        }
    }

    /// 收到后台的答案就记进账本，顺便告诉界面「变了」喵
    pub fn poll(&mut self) -> bool {
        let mut changed = false;
        while let Ok((path, size)) = self.rx.try_recv() {
            self.inflight.remove(&path);
            self.cache.insert(path, size);
            changed = true;
        }
        changed
    }

    /// 问一句这个文件夹有多重：数好了就直接给，没数好就排个队喵~
    pub fn size_of(&mut self, path: &Path) -> Option<u64> {
        if let Some(size) = self.cache.get(path) {
            return *size;
        }
        self.queue(path);
        None
    }

    /// 排个队去数，同一只文件夹不重复排队喵~
    fn queue(&mut self, path: &Path) {
        if !self.inflight.insert(path.to_path_buf()) {
            return;
        }
        // 账本别长得太大，超过就从头记喵~
        if self.cache.len() > 4096 {
            self.cache.clear();
        }
        let _ = self.tx.send(path.to_path_buf());
    }

    /// 只是提前暖一下，排队里已经挤着活儿就先不凑热闹喵~
    pub fn prefetch(&mut self, path: &Path) {
        if self.cache.contains_key(path) || self.inflight.contains(path) || self.inflight.len() >= 2 {
            return;
        }
        self.queue(path);
    }

    /// 目录变过了，它和它家小孩子的尺寸要重新数喵~
    pub fn forget(&mut self, dir: &Path) {
        self.cache.retain(|path, _| path.as_path() != dir && path.parent() != Some(dir));
    }
}

impl Default for DirSizes {
    fn default() -> Self {
        Self::new()
    }
}

pub fn settings_option_count(category: usize) -> usize {
    match category {
        0 => 5,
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
        // 一条小通道：主线程把目录丢进去，后台小助手慢慢问 git 喵~
        let (git_tx, request_rx) = std::sync::mpsc::channel::<(usize, u64, PathBuf)>();
        let (result_tx, git_rx) =
            std::sync::mpsc::channel::<(usize, u64, PathBuf, Option<fsx::GitStatus>)>();
        std::thread::spawn(move || {
            // 抖一抖再跑：连着翻目录的时候只问最新那一层喵~
            while let Ok(mut request) = request_rx.recv() {
                while let Ok(next) = request_rx.try_recv() {
                    request = next;
                }
                std::thread::sleep(Duration::from_millis(90));
                while let Ok(next) = request_rx.try_recv() {
                    request = next;
                }
                let (index, seq, dir) = request;
                let status = fsx::git_status(&dir);
                if result_tx.send((index, seq, dir, status)).is_err() {
                    break;
                }
            }
        });
        // 另一条小通道：递归搜索也丢给后台跑，敲字不用等它数完喵~
        let (search_tx, search_job_rx) = std::sync::mpsc::channel::<SearchRequest>();
        let (search_done_tx, search_rx) = std::sync::mpsc::channel::<SearchAnswer>();
        std::thread::spawn(move || {
            while let Ok(mut job) = search_job_rx.recv() {
                // 手指还在敲，就只跑最后那一下喵~
                while let Ok(next) = search_job_rx.try_recv() {
                    job = next;
                }
                std::thread::sleep(Duration::from_millis(70));
                while let Ok(next) = search_job_rx.try_recv() {
                    job = next;
                }
                let (results, truncated) = fsx::search(&job.base, job.show_hidden, &job.query, 500);
                if search_done_tx.send(SearchAnswer { seq: job.seq, results, truncated }).is_err() {
                    break;
                }
            }
        });
        let mut app = Self {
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
            dir_sizes: DirSizes::new(),
            starship: crate::starship::Bar::new(),
            search_tx,
            search_rx,
            search_seq: 0,
            git_tx,
            git_rx,
            git_seq: [0; 2],
            pending_convert: None,
            converting: false,
            pending_config: None,
            pending_summary: None,
        };
        app.request_git();
        app
    }

    // 只给仓库里的窗格排队，省得在普通目录瞎跑 git 喵~
    pub fn request_git(&mut self) {
        if !self.settings.git_status {
            // 开关关掉就把之前的标记擦干净，不占地方喵~
            for pane in &mut self.panes {
                pane.git = None;
                pane.git_root = None;
                pane.git_marks = fsx::GitMarks::default();
                pane.apply_git_marks();
            }
            return;
        }
        for index in 0..2 {
            let pane = &self.panes[index];
            if pane.archive.is_some() || pane.git_root.is_none() {
                continue;
            }
            let dir = pane.path.clone();
            self.git_seq[index] += 1;
            let seq = self.git_seq[index];
            let _ = self.git_tx.send((index, seq, dir));
        }
    }

    // 收到后台小助手的答案就贴到窗格上，顺便说一声“变了”喵
    pub fn poll_git(&mut self) -> bool {
        if !self.settings.git_status {
            return false;
        }
        let mut changed = false;
        loop {
            match self.git_rx.try_recv() {
                Ok((index, seq, dir, status)) => {
                    if seq == self.git_seq[index] && dir == self.panes[index].path {
                        let root = fsx::git_root(&dir);
                        self.panes[index].set_git(root, status);
                        changed = true;
                    }
                }
                Err(_) => break,
            }
        }
        changed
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
            self.dir_sizes.forget(&pane.path);
            pane.reload(&settings);
        }
        self.request_git();
    }

    pub fn refresh(&mut self, index: usize) {
        let settings = self.settings.clone();
        self.dir_sizes.forget(&self.panes[index].path);
        self.panes[index].reload(&settings);
        self.request_git();
    }

    /// 后台小助手数完一个文件夹就翻开账本，界面跟着重画一格喵~
    pub fn poll_dir_sizes(&mut self) -> bool {
        self.dir_sizes.poll()
    }

    /// 递归搜索的结果回来了就贴进搜索窗口，慢半拍也不会贴错喵~
    pub fn poll_search(&mut self) -> bool {
        let mut changed = false;
        while let Ok(answer) = self.search_rx.try_recv() {
            if answer.seq != self.search_seq {
                continue;
            }
            if let Modal::Search(search) = &mut self.modal {
                search.results = answer.results;
                search.truncated = answer.truncated;
                search.selected = 0;
                search.offset = 0;
                search.pending = false;
                changed = true;
            }
        }
        changed
    }

    /// 把递归搜索排给后台，顺便记一个新序号喵~
    pub fn queue_search(&mut self) {
        let (base, query, show_hidden) = match &self.modal {
            Modal::Search(search) => (
                search.base.clone(),
                search.chars.iter().collect::<String>(),
                self.settings.show_hidden,
            ),
            _ => return,
        };
        self.search_seq += 1;
        let seq = self.search_seq;
        if let Modal::Search(search) = &mut self.modal {
            search.pending = true;
        }
        let _ = self.search_tx.send(SearchRequest { seq, base, query, show_hidden });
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
        // 配置先攒着，界面空下来才落盘，按 Esc 就不用等磁盘喵~
        let Some(path) = self.config_path.clone() else { return };
        let s = &self.settings;
        let mut text = format!(
            "# 67 · 配置文件\n\n[appearance]\ntheme = {}\nshow_meta = {}\nstarship = {}\ngit_status = {}\ngraphics = \"{}\"\n\n[browse]\nshow_hidden = {}\ndirs_first = {}\nsort = \"{}\"\n\n[actions]\nconfirm_delete = {}\n",
            s.theme,
            s.show_meta,
            s.starship,
            s.git_status,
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
        self.pending_config = Some((path, text));
    }

    // 真到了要落盘的时候才写，界面早就不卡了喵~
    pub fn flush_config(&mut self) {
        let Some((path, text)) = self.pending_config.take() else { return };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(&path, text.as_bytes());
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
            "starship" | "topbar" => data.starship = parse_bool(value),
            "git_status" | "git" => data.git_status = parse_bool(value),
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
