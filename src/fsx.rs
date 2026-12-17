// 文件世界的小工具箱喵~ 读取、搬运、称重都归这里管
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::SystemTime;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SortMode {
    Name,
    NameDesc,
    Size,
    Modified,
}

impl SortMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Name => "名称 ↑",
            Self::NameDesc => "名称 ↓",
            Self::Size => "大小 ↓",
            Self::Modified => "修改时间 ↓",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Name => Self::NameDesc,
            Self::NameDesc => Self::Size,
            Self::Size => Self::Modified,
            Self::Modified => Self::Name,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::Name => Self::Modified,
            Self::NameDesc => Self::Name,
            Self::Size => Self::NameDesc,
            Self::Modified => Self::Size,
        }
    }
}

pub fn clean(text: &str) -> String {
    // 干净的名字直接抄一份，省得逐字跑一遍喵~
    if !text.chars().any(|ch| ch.is_control() || matches!(ch as u32, 0x202a..=0x202e | 0x2066..=0x2069)) {
        return text.to_string();
    }
    text.chars()
        .map(|ch| {
            let bidi = matches!(ch as u32, 0x202a..=0x202e | 0x2066..=0x2069);
            if ch.is_control() || bidi { '·' } else { ch }
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Dir,
    DirConfig,
    DirGit,
    DirKey,
    DirDownload,
    DirDocument,
    DirImage,
    DirMusic,
    DirVideo,
    DirDesktop,
    DirHome,
    DirBuild,
    DirNode,
    DirSource,
    DirArchive,
    DirTemp,
    Link,
    Rust,
    Source,
    Python,
    Javascript,
    Typescript,
    Go,
    Java,
    Php,
    Ruby,
    Lua,
    C,
    Cpp,
    Html,
    Css,
    Shell,
    Docker,
    Make,
    CMake,
    License,
    Env,
    Key,
    Cert,
    Image,
    Video,
    Audio,
    Archive,
    Package,
    Disk,
    Pdf,
    Document,
    Spreadsheet,
    Presentation,
    Database,
    Sql,
    Font,
    Log,
    Csv,
    Text,
    Markdown,
    Config,
    Lock,
    Git,
    Exec,
    Binary,
    Generic,
}

pub fn glyph(kind: Kind) -> &'static str {
    match kind {
        Kind::Dir => "\u{f07b}",
        Kind::DirConfig => "\u{f013}",
        Kind::DirGit => "\u{f1d3}",
        Kind::DirKey => "\u{f084}",
        Kind::DirDownload => "\u{f019}",
        Kind::DirDocument => "\u{f02d}",
        Kind::DirImage => "\u{f03e}",
        Kind::DirMusic => "\u{f001}",
        Kind::DirVideo => "\u{f03d}",
        Kind::DirDesktop => "\u{f108}",
        Kind::DirHome => "\u{f015}",
        Kind::DirBuild => "\u{f0ad}",
        Kind::DirNode => "\u{f1b2}",
        Kind::DirSource => "\u{f121}",
        Kind::DirArchive => "\u{f1c6}",
        Kind::DirTemp => "\u{f1f8}",
        Kind::Link => "\u{f0c1}",
        Kind::Rust => "\u{e7a8}",
        Kind::Source => "\u{f121}",
        Kind::Python => "\u{e73c}",
        Kind::Javascript => "\u{e74e}",
        Kind::Typescript => "\u{e628}",
        Kind::Go => "\u{e627}",
        Kind::Java => "\u{e738}",
        Kind::Php => "\u{e73d}",
        Kind::Ruby => "\u{e739}",
        Kind::Lua => "\u{e620}",
        Kind::C => "\u{e61e}",
        Kind::Cpp => "\u{e61d}",
        Kind::Html => "\u{e736}",
        Kind::Css => "\u{e749}",
        Kind::Shell => "\u{f120}",
        Kind::Docker => "\u{e7b0}",
        Kind::Make => "\u{f0ad}",
        Kind::CMake => "\u{f0ad}",
        Kind::License => "\u{f0a3}",
        Kind::Env => "\u{f084}",
        Kind::Key => "\u{f084}",
        Kind::Cert => "\u{f0a3}",
        Kind::Image => "\u{f1c5}",
        Kind::Video => "\u{f03d}",
        Kind::Audio => "\u{f001}",
        Kind::Archive => "\u{f1c6}",
        Kind::Package => "\u{f1b2}",
        Kind::Disk => "\u{f0a0}",
        Kind::Pdf => "\u{f1c1}",
        Kind::Document => "\u{f1c2}",
        Kind::Spreadsheet => "\u{f1c3}",
        Kind::Presentation => "\u{f1c4}",
        Kind::Database => "\u{f1c0}",
        Kind::Sql => "\u{f1c0}",
        Kind::Font => "\u{f031}",
        Kind::Log => "\u{f0f6}",
        Kind::Csv => "\u{f0ce}",
        Kind::Text => "\u{f15c}",
        Kind::Markdown => "\u{f48a}",
        Kind::Config => "\u{f013}",
        Kind::Lock => "\u{f023}",
        Kind::Git => "\u{f1d3}",
        Kind::Exec => "\u{f120}",
        Kind::Binary => "\u{f2db}",
        Kind::Generic => "\u{f15b}",
    }
}

#[derive(Clone, Default)]
pub struct IconRules {
    pub files: Vec<(String, String)>,
    pub extensions: Vec<(String, String)>,
    pub dirs: Vec<(String, String)>,
}

impl IconRules {
    pub fn icon_for(&self, name: &str, is_dir: bool) -> Option<String> {
        if name.chars().any(char::is_uppercase) {
            let lower = name.to_lowercase();
            return self.icon_for_lower(&lower, is_dir);
        }
        self.icon_for_lower(name, is_dir)
    }

    // 已经小写好的名字就直接用，少做一次转换喵~
    pub fn icon_for_lower(&self, lower: &str, is_dir: bool) -> Option<String> {
        if is_dir {
            return self.dirs.iter().find(|(key, _)| *key == lower).map(|(_, icon)| icon.clone());
        }
        if let Some((_, icon)) = self.files.iter().find(|(key, _)| *key == lower) {
            return Some(icon.clone());
        }
        let mut best: Option<&(String, String)> = None;
        for rule in &self.extensions {
            let (key, _) = rule;
            let fits = lower.len() > key.len() + 1
                && lower.ends_with(key)
                && lower.as_bytes()[lower.len() - key.len() - 1] == b'.';
            if fits && best.is_none_or(|current| key.len() > current.0.len()) {
                best = Some(rule);
            }
        }
        best.map(|(_, icon)| icon.clone())
    }
}

pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    /// 名字带点的小家伙就藏在这儿喵~
    pub dot: bool,
    /// 排小队用的小写名，比较时就不用再分配喵~
    pub sort_key: String,
    pub is_dir: bool,
    pub is_symlink: bool,
    pub size: u64,
    pub modified: Option<SystemTime>,
    pub kind: Kind,
    pub icon: Option<String>,
    pub git: Option<String>,
    pub meta_loaded: bool,
}

impl Entry {
    pub fn load_meta(&mut self) {
        if self.meta_loaded {
            return;
        }
        self.meta_loaded = true;
        let Ok(link_meta) = fs::symlink_metadata(&self.path) else { return };
        let target_meta = if self.is_symlink { fs::metadata(&self.path).ok() } else { None };
        let meta = target_meta.as_ref().unwrap_or(&link_meta);
        self.is_dir = meta.is_dir();
        if self.is_symlink && target_meta.is_some() {
            self.size = link_meta.len();
            self.modified = link_meta.modified().ok();
        } else {
            self.size = meta.len();
            self.modified = meta.modified().ok();
        }
        self.kind = classify(&self.path, self.is_dir, self.is_symlink, Some(meta));
    }
}

pub fn read_entries(
    dir: &Path,
    show_hidden: bool,
    dirs_first: bool,
    sort: SortMode,
    icons: &IconRules,
) -> io::Result<Vec<Entry>> {
    let eager_meta = matches!(sort, SortMode::Size | SortMode::Modified);
    let mut out = Vec::new();
    for item in fs::read_dir(dir)? {
        let Ok(item) = item else { continue };
        let Ok(file_type) = item.file_type() else { continue };
        let is_symlink = file_type.is_symlink();
        let is_dir = file_type.is_dir();
        // 名字只小写一次，排序和图标都拿它来用喵~
        let raw_name = item.file_name().to_string_lossy().into_owned();
        let dot = raw_name.starts_with('.');
        if !show_hidden && dot {
            continue;
        }
        let name = clean(&raw_name);
        let lower = if raw_name.bytes().any(|b| b.is_ascii_uppercase()) {
            raw_name.to_ascii_lowercase()
        } else {
            raw_name.clone()
        };
        let path = item.path();
        let kind = if is_symlink { Kind::Link } else { classify_lower(&lower, is_dir, None) };
        let icon = icons.icon_for_lower(&lower, is_dir);
        let mut entry = Entry {
            path,
            sort_key: lower,
            name,
            dot,
            is_dir,
            is_symlink,
            size: 0,
            modified: None,
            kind,
            icon,
            git: None,
            meta_loaded: false,
        };
        if eager_meta || is_symlink {
            entry.load_meta();
        }
        out.push(entry);
    }

    // 排序不额外分配，直接拿现成的小写名比较喵~
    let rank = |entry: &Entry| (u8::from(!(dirs_first && entry.is_dir)), entry.dot);
    match sort {
        SortMode::Name => out.sort_unstable_by(|a, b| rank(a).cmp(&rank(b)).then_with(|| a.sort_key.cmp(&b.sort_key))),
        SortMode::NameDesc => out.sort_unstable_by(|a, b| {
            rank(a).cmp(&rank(b)).then_with(|| b.sort_key.cmp(&a.sort_key))
        }),
        SortMode::Size => out.sort_unstable_by(|a, b| {
            rank(a)
                .cmp(&rank(b))
                .then_with(|| b.size.cmp(&a.size))
                .then_with(|| a.sort_key.cmp(&b.sort_key))
        }),
        SortMode::Modified => out.sort_unstable_by(|a, b| {
            rank(a)
                .cmp(&rank(b))
                .then_with(|| b.modified.cmp(&a.modified))
                .then_with(|| a.sort_key.cmp(&b.sort_key))
        }),
    }
    Ok(out)

}

fn classify(path: &Path, is_dir: bool, is_symlink: bool, meta: Option<&fs::Metadata>) -> Kind {
    if is_symlink {
        return Kind::Link;
    }
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    classify_lower(&name, is_dir, meta)
}

// 已经小写好的名字直接判断，省得每个文件再转换一次喵~
fn classify_lower(name: &str, is_dir: bool, meta: Option<&fs::Metadata>) -> Kind {
    if is_dir {
        return dir_kind(name);
    }
    match name {
        "dockerfile" | "containerfile" | ".dockerignore" => return Kind::Docker,
        "makefile" | "gnumakefile" | "justfile" | "procfile" => return Kind::Make,
        "cmakelists.txt" => return Kind::CMake,
        "license" | "licence" | "copying" | "notice" | "authors" | "contributors" => return Kind::License,
        "cargo.toml" | "cargo.lock" => return Kind::Rust,
        "package.json" | "package-lock.json" | "yarn.lock" | "pnpm-lock.yaml" | "bun.lockb" => {
            return Kind::Package;
        }
        "pyproject.toml" | "pipfile" | "setup.py" | "requirements.txt" | "poetry.lock" => return Kind::Python,
        "go.mod" | "go.sum" => return Kind::Go,
        "docker-compose.yml" | "docker-compose.yaml" | "compose.yml" | "compose.yaml" => return Kind::Docker,
        "tsconfig.json" | "deno.json" => return Kind::Typescript,
        "pom.xml" | "build.gradle" | "settings.gradle" | "gradle.properties" => return Kind::Java,
        "gemfile" | "rakefile" | "gemfile.lock" => return Kind::Ruby,
        "composer.json" | "composer.lock" => return Kind::Php,
        ".editorconfig" | ".npmrc" | ".yarnrc" | ".prettierrc" | ".prettierignore" | ".vimrc" => {
            return Kind::Config;
        }
        ".eslintrc" | ".eslintrc.js" | ".eslintrc.json" | ".babelrc" => return Kind::Javascript,
        ".gitignore" | ".gitattributes" | ".gitmodules" | ".gitconfig" => return Kind::Git,
        ".bashrc" | ".zshrc" | ".profile" | ".bash_profile" | ".zprofile" => return Kind::Shell,
        _ => {}
    }
    if name == ".env" || name.starts_with(".env.") {
        return Kind::Env;
    }
    if name == "readme" || name.starts_with("readme.") {
        return Kind::Markdown;
    }
    let ext = match name.rfind('.') {
        Some(pos) if pos + 1 < name.len() => &name[pos + 1..],
        _ => "",
    };
    match ext {
        "rs" | "ron" => Kind::Rust,
        "py" | "pyi" | "pyw" | "ipynb" => Kind::Python,
        "js" | "mjs" | "cjs" | "jsx" | "vue" | "svelte" | "astro" | "coffee" | "civet" => Kind::Javascript,
        "ts" | "tsx" | "mts" | "cts" => Kind::Typescript,
        "go" => Kind::Go,
        "java" | "kt" | "kts" | "scala" | "groovy" | "swift" | "zig" => Kind::Java,
        "vim" | "el" | "clj" | "cljs" | "cljc" | "hs" | "lhs" | "ml" | "mli" | "ex" | "exs"
        | "erl" | "hrl" | "fs" | "fsx" | "cs" | "nim" | "v" | "sol" | "dart" | "r" | "jl"
        | "pl" | "pm" | "tcl" | "awk" | "graphql" | "gql" | "proto" | "thrift" | "asm" | "s"
        | "nix" | "d" | "hx" | "pas" | "vb" | "f" | "f90" | "for" | "cob" | "adb" | "ads"
        | "sml" | "scm" | "rkt" | "lisp" => Kind::Source,
        "php" => Kind::Php,
        "rb" => Kind::Ruby,
        "lua" => Kind::Lua,
        "c" | "h" | "m" => Kind::C,
        "cc" | "cpp" | "cxx" | "hpp" | "hh" | "hxx" => Kind::Cpp,
        "html" | "htm" | "xhtml" | "hbs" | "ejs" | "pug" | "svelte.html" => Kind::Html,
        "css" | "scss" | "sass" | "less" | "styl" => Kind::Css,
        "sh" | "bash" | "zsh" | "fish" | "ksh" | "ps1" | "psm1" | "bat" | "cmd" | "nu" => Kind::Shell,
        "toml" | "yaml" | "yml" | "json" | "jsonc" | "json5" | "ini" | "conf" | "cfg" | "desktop"
        | "xml" | "plist" | "properties" | "service" => Kind::Config,
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "bmp" | "ico" | "avif" | "tif" | "tiff" => {
            Kind::Image
        }
        "mp4" | "mkv" | "mov" | "webm" | "avi" | "flv" | "m4v" | "wmv" => Kind::Video,
        "mp3" | "flac" | "wav" | "ogg" | "m4a" | "opus" | "aac" | "wma" => Kind::Audio,
        "zip" | "tar" | "gz" | "xz" | "zst" | "zstd" | "7z" | "rar" | "bz2" | "tgz" | "tbz2"
        | "tbz" | "txz" | "tzst" | "jar" | "war" | "ear" | "cbz" | "cbr" | "cab" | "ar"
        | "cpio" | "lz" | "lzma" | "lzo" | "z" | "chm" => Kind::Archive,
        "deb" | "rpm" | "apk" | "pkg" | "snap" | "flatpak" | "appimage" | "msi" => Kind::Package,
        "iso" | "img" | "dmg" | "vhd" | "vdi" | "qcow2" | "raw" => Kind::Disk,
        "pdf" => Kind::Pdf,
        "doc" | "docx" | "odt" | "rtf" | "pages" | "epub" | "mobi" | "azw3" | "djvu" | "tex"
        | "typ" => Kind::Document,
        "xls" | "xlsx" | "xlsm" | "ods" | "numbers" => Kind::Spreadsheet,
        "ppt" | "pptx" | "odp" | "keynote" => Kind::Presentation,
        "db" | "sqlite" | "sqlite3" | "sqlitedb" | "mdb" | "mdbx" | "ldb" => Kind::Database,
        "sql" => Kind::Sql,
        "ttf" | "otf" | "ttc" | "otc" | "woff" | "woff2" | "eot" | "pfb" | "pfm" => Kind::Font,
        "log" => Kind::Log,
        "csv" | "tsv" | "psv" => Kind::Csv,
        "md" | "markdown" | "mdx" => Kind::Markdown,
        "txt" | "text" | "rst" | "org" | "adoc" | "srt" | "vtt" | "ass" | "ssa" | "nfo"
        | "ics" | "patch" | "diff" => Kind::Text,
        "lock" => Kind::Lock,
        "gitignore" | "gitattributes" | "gitmodules" | "gitkeep" => Kind::Git,
        "pem" | "key" | "p12" | "pfx" | "asc" | "gpg" | "kdbx" => Kind::Key,
        "crt" | "cer" | "der" | "p7b" | "p7c" | "jks" => Kind::Cert,
        "exe" | "bin" | "o" | "so" | "dylib" | "a" | "dll" | "class" | "wasm" | "elf" | "pyc"
        | "pyo" | "dex" | "part" | "crdownload" | "torrent" => Kind::Binary,
        _ => {
            if meta.is_some_and(executable) {
                Kind::Exec
            } else {
                Kind::Generic
            }
        }
    }
}

fn dir_kind(name: &str) -> Kind {
    match name {
        ".git" | ".github" | ".gitlab" => Kind::DirGit,
        ".config" | ".local" | "config" | "etc" | ".vscode" | ".idea" | ".cargo" | ".rustup"
        | ".npm" | ".gradle" | ".m2" => Kind::DirConfig,
        ".ssh" | ".gnupg" | "keys" => Kind::DirKey,
        "downloads" | "download" => Kind::DirDownload,
        "documents" | "docs" | "document" => Kind::DirDocument,
        "pictures" | "photos" | "images" | "screenshots" => Kind::DirImage,
        "music" | "audio" => Kind::DirMusic,
        "videos" | "video" | "movies" => Kind::DirVideo,
        "desktop" => Kind::DirDesktop,
        "home" => Kind::DirHome,
        "target" | "build" | "dist" | "out" | "bin" | "obj" => Kind::DirBuild,
        "node_modules" | "vendor" | "packages" | "venv" | ".venv" => Kind::DirNode,
        "src" | "source" | "sources" | "include" | "projects" | "project" | "workspace"
        | "workspaces" | "repos" | "code" | "dev" | "tests" | "test" | "spec" | "examples"
        | "scripts" | "tools" | "assets" | "public" | "static" | "resources" => Kind::DirSource,
        "archive" | "archives" |         "backups" | "backup" | "logs" => Kind::DirArchive,
        "tmp" | "temp" | "cache" | ".cache" => Kind::DirTemp,
        _ => Kind::Dir,
    }
}

#[cfg(unix)]
fn executable(meta: &fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn executable(_meta: &fs::Metadata) -> bool {
    false
}

pub fn human_size(n: u64) -> String {
    const UNITS: [&str; 5] = ["B", "K", "M", "G", "T"];
    let mut value = n as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{n}B")
    } else if value < 10.0 {
        format!("{value:.1}{}", UNITS[unit])
    } else {
        format!("{value:.0}{}", UNITS[unit])
    }
}

pub fn age(modified: Option<SystemTime>) -> String {
    let Some(then) = modified else { return "—".into() };
    let secs = match SystemTime::now().duration_since(then) {
        Ok(d) => d.as_secs(),
        Err(_) => return "刚刚".into(),
    };
    match secs {
        0..=59 => "刚刚".into(),
        60..=3599 => format!("{}m", secs / 60),
        3600..=86_399 => format!("{}h", secs / 3600),
        86_400..=604_799 => format!("{}d", secs / 86_400),
        604_800..=2_591_999 => format!("{}w", secs / 604_800),
        2_592_000..=31_535_999 => format!("{}mo", secs / 2_592_000),
        _ => format!("{}y", secs / 31_536_000),
    }
}

/// 递归数一数文件夹有多沉喵~ 只在后台小助手线程里跑，上限防止掉进无底洞
pub fn dir_size(path: &Path) -> Option<u64> {
    // 太多小东西就数到这儿收手，界面不能为它等太久喵~
    const LIMIT: usize = 400_000;
    let mut total = 0u64;
    let mut seen = 0usize;
    let mut stack: Vec<PathBuf> = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(read) = fs::read_dir(&dir) else { continue };
        for item in read.flatten() {
            seen += 1;
            if seen > LIMIT {
                return Some(total);
            }
            // 不跟着符号链接跑，免得绕圈圈喵~
            let Ok(meta) = item.file_type() else { continue };
            if meta.is_dir() {
                stack.push(item.path());
            } else if meta.is_file() {
                if let Ok(info) = item.metadata() {
                    total = total.saturating_add(info.len());
                }
            }
        }
    }
    Some(total)
}

pub fn lexists(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

pub fn remove_path(path: &Path) -> io::Result<()> {
    let meta = fs::symlink_metadata(path)?;
    if meta.is_dir() && !meta.file_type().is_symlink() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    }
}

/// 只认真正的文件夹，符号链接指向的文件夹不算喵~
pub fn is_real_dir(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir())
}

/// 两个路径是不是同一个东西（连硬链接也认得出来）喵~
pub fn same_file(a: &Path, b: &Path) -> bool {
    if a == b {
        return true;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if let (Ok(ma), Ok(mb)) = (fs::symlink_metadata(a), fs::symlink_metadata(b)) {
            return ma.dev() == mb.dev() && ma.ino() == mb.ino();
        }
    }
    false
}

/// 一边是文件夹、另一边不是的时候不能硬盖，要留两份喵~
pub fn type_mismatch(a: &Path, b: &Path) -> bool {
    if fs::symlink_metadata(a).is_err() || fs::symlink_metadata(b).is_err() {
        return false;
    }
    is_real_dir(a) != is_real_dir(b)
}

/// 把「名字 (数字).后缀」拆成 (名字, 后缀, 下一个数字) 喵~ 隐藏文件整个当名字
fn split_numbered(name: &str, is_dir: bool) -> (String, String, u32) {
    const TAR_EXTS: [&str; 5] = [".tar.gz", ".tar.xz", ".tar.bz2", ".tar.zst", ".tar.lz4"];
    let (base, ext) = if name.starts_with('.') || is_dir {
        // 隐藏文件和文件夹整个名字都算主体，别把「v1.2」拆成「v1 (1).2」喵~
        (name.to_string(), String::new())
    } else if let Some(tar_ext) = TAR_EXTS.iter().find(|ext| name.ends_with(**ext)) {
        (name[..name.len() - tar_ext.len()].to_string(), tar_ext.to_string())
    } else {
        match name.rfind('.') {
            Some(pos) if pos > 0 => (name[..pos].to_string(), name[pos..].to_string()),
            _ => (name.to_string(), String::new()),
        }
    };
    // 已经叫「报告 (2)」的话，下次就从「报告 (3)」接着数喵~
    if let Some(open) = base.rfind(" (") {
        if base.ends_with(')') {
            let digits = &base[open + 2..base.len() - 1];
            if !digits.is_empty() && digits.chars().all(|ch| ch.is_ascii_digit()) {
                if let Ok(n) = digits.parse::<u32>() {
                    return (base[..open].to_string(), ext, n.saturating_add(1));
                }
            }
        }
    }
    (base, ext, 1)
}

pub fn unique_path(dest: &Path) -> PathBuf {
    if !lexists(dest) {
        return dest.to_path_buf();
    }
    let parent = dest.parent().unwrap_or(Path::new(""));
    let some_name = dest
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".into());
    let (base, ext, start) = split_numbered(&some_name, is_real_dir(dest));
    for i in start.max(1)..10_000 {
        let candidate = parent.join(format!("{base} ({i}){ext}"));
        if !lexists(&candidate) {
            return candidate;
        }
    }
    dest.to_path_buf()
}

pub fn copy_path(src: &Path, dst: &Path, overwrite: bool) -> io::Result<()> {
    // 自己复制自己会把源删掉喵！直接当已经复制好啦~
    if same_file(src, dst) {
        return Ok(());
    }
    let meta = fs::symlink_metadata(src)?;
    let src_is_dir = meta.is_dir() && !meta.file_type().is_symlink();
    let dst_meta = fs::symlink_metadata(dst).ok();
    let dst_is_dir = dst_meta.as_ref().is_some_and(|m| m.is_dir() && !m.file_type().is_symlink());

    if meta.file_type().is_symlink() {
        if dst_meta.is_some() {
            if !overwrite {
                return Err(io::Error::new(io::ErrorKind::AlreadyExists, "目标已存在"));
            }
            if dst_is_dir {
                return Err(io::Error::new(io::ErrorKind::InvalidInput, "不能拿符号链接覆盖文件夹喵"));
            }
            remove_path(dst)?;
        }
        let target = fs::read_link(src)?;
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(target, dst)?;
            return Ok(());
        }
        #[cfg(not(unix))]
        {
            let _ = target;
            return Err(io::Error::new(io::ErrorKind::Unsupported, "此平台暂不支持复制符号链接"));
        }
    }
    if src_is_dir {
        if dst.starts_with(src) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "不能把文件夹搬进它自己"));
        }
        if dst_meta.is_some() {
            if !overwrite {
                return Err(io::Error::new(io::ErrorKind::AlreadyExists, "目标已存在"));
            }
            if !dst_is_dir {
                remove_path(dst)?;
            }
        }
        // 文件夹覆盖文件夹时合并在里面，不把对面独有的小东西弄丢喵~
        fs::create_dir_all(dst)?;
        for item in fs::read_dir(src)? {
            let item = item?;
            let child_src = item.path();
            let mut child_dst = dst.join(item.file_name());
            let child_src_dir = item.file_type().is_ok_and(|kind| kind.is_dir() && !kind.is_symlink());
            if overwrite && lexists(&child_dst) {
                let child_dst_dir = is_real_dir(&child_dst);
                if child_src_dir != child_dst_dir {
                    // 子项一个是文件一个是文件夹的话，也改成加编号留两份喵~
                    child_dst = unique_path(&child_dst);
                }
            }
            copy_path(&child_src, &child_dst, overwrite)?;
        }
        return Ok(());
    }
    if let Some(existing) = &dst_meta {
        if !overwrite {
            return Err(io::Error::new(io::ErrorKind::AlreadyExists, "目标已存在"));
        }
        if dst_is_dir {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "不能拿文件覆盖文件夹喵"));
        }
        if existing.file_type().is_symlink() {
            // 符号链接先摘掉，免得写到它指着的另一头去喵~
            remove_path(dst)?;
        }
    }
    match fs::copy(src, dst) {
        Ok(_) => Ok(()),
        Err(err) if err.kind() == io::ErrorKind::PermissionDenied && dst_meta.is_some() => {
            // 只读的旧文件盖不动，就先请走再放新的喵~
            remove_path(dst)?;
            fs::copy(src, dst)?;
            Ok(())
        }
        Err(err) => Err(err),
    }
}

pub struct Info {
    pub name: String,
    pub kind: String,
    pub icon_kind: Kind,
    pub is_dir: bool,
    pub target: Option<PathBuf>,
    pub size: u64,
    pub size_text: String,
    pub mode_octal: String,
    pub mode_text: String,
    pub uid: u32,
    pub gid: u32,
    pub owner: String,
    pub group: String,
    pub modified: String,
    pub accessed: String,
    pub created: String,
    pub inode: u64,
    pub links: u64,
    pub device: u64,
    pub blocks: u64,
    pub block_size: u64,
    pub children: Option<usize>,
}

pub fn info(path: &Path) -> io::Result<Info> {
    use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};

    let link_meta = fs::symlink_metadata(path)?;
    let meta = fs::metadata(path).unwrap_or_else(|_| link_meta.clone());
    let file_type = link_meta.file_type();
    let is_symlink = file_type.is_symlink();
    let kind = if file_type.is_dir() {
        "文件夹"
    } else if is_symlink {
        "符号链接"
    } else if file_type.is_file() {
        "普通文件"
    } else if file_type.is_block_device() {
        "块设备"
    } else if file_type.is_char_device() {
        "字符设备"
    } else if file_type.is_fifo() {
        "管道 / FIFO"
    } else if file_type.is_socket() {
        "套接字"
    } else {
        "未知类型"
    };
    let target = if is_symlink { fs::read_link(path).ok() } else { None };
    let children = if meta.is_dir() {
        fs::read_dir(path).ok().map(|items| items.filter_map(Result::ok).count())
    } else {
        None
    };
    let mode = meta.permissions().mode();
    let uid = meta.uid();
    let gid = meta.gid();
    let name = path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned();
    Ok(Info {
        name: clean(&name),
        kind: kind.into(),
        icon_kind: classify(path, meta.is_dir(), is_symlink, Some(&meta)),
        is_dir: meta.is_dir(),
        target,
        size: meta.size(),
        size_text: if meta.is_dir() { "—".into() } else { human_size(meta.size()) },
        mode_octal: format!("{:04o}", mode & 0o7777),
        mode_text: symbolic_mode(mode, &file_type),
        uid,
        gid,
        owner: id_name("/etc/passwd", uid).unwrap_or_else(|| uid.to_string()),
        group: id_name("/etc/group", gid).unwrap_or_else(|| gid.to_string()),
        modified: meta.modified().map(format_time).unwrap_or_else(|_| "—".into()),
        accessed: meta.accessed().map(format_time).unwrap_or_else(|_| "—".into()),
        created: meta.created().map(format_time).unwrap_or_else(|_| "—".into()),
        inode: meta.ino(),
        links: meta.nlink(),
        device: meta.dev(),
        blocks: meta.blocks(),
        block_size: meta.blksize(),
        children,
    })
}

fn id_name(file: &str, id: u32) -> Option<String> {
    let text = fs::read_to_string(file).ok()?;
    text.lines().find_map(|line| {
        let fields: Vec<&str> = line.split(':').collect();
        if fields.len() >= 3 && fields[2].parse::<u32>().ok() == Some(id) {
            Some(fields[0].to_string())
        } else {
            None
        }
    })
}

fn symbolic_mode(mode: u32, file_type: &fs::FileType) -> String {
    use std::os::unix::fs::FileTypeExt;
    let mut out = String::with_capacity(10);
    out.push(if file_type.is_dir() {
        'd'
    } else if file_type.is_symlink() {
        'l'
    } else if file_type.is_block_device() {
        'b'
    } else if file_type.is_char_device() {
        'c'
    } else if file_type.is_fifo() {
        'p'
    } else if file_type.is_socket() {
        's'
    } else {
        '-'
    });
    for shift in [6u32, 3, 0] {
        let bits = (mode >> shift) & 0o7;
        out.push(if bits & 0o4 != 0 { 'r' } else { '-' });
        out.push(if bits & 0o2 != 0 { 'w' } else { '-' });
        let x = bits & 0o1 != 0;
        let special = match shift {
            6 => mode & 0o4000 != 0,
            3 => mode & 0o2000 != 0,
            _ => mode & 0o1000 != 0,
        };
        out.push(match (special, x) {
            (false, true) => 'x',
            (false, false) => '-',
            (true, true) if shift == 0 => 't',
            (true, false) if shift == 0 => 'T',
            (true, true) => 's',
            (true, false) => 'S',
        });
    }
    out
}

// 时间格式化不再去叫 date 小帮手啦，省下一次 fork 喵~
// 时区偏移只问系统一次，之后全靠小算盘
fn local_offset() -> i64 {
    static OFFSET: LazyLock<i64> = LazyLock::new(|| {
        let offset = || -> Option<i64> {
            let text = std::process::Command::new("date").arg("+%z").output().ok()?;
            let text = String::from_utf8(text.stdout).ok()?;
            let text = text.trim().to_string();
            let sign = match text.as_bytes().first() {
                Some(b'+') => 1,
                Some(b'-') => -1,
                _ => return None,
            };
            let digits: String = text.chars().filter(char::is_ascii_digit).collect();
            if digits.len() < 2 {
                return None;
            }
            let hours: i64 = digits.get(..2)?.parse().ok()?;
            let mins: i64 = digits.get(2..4).unwrap_or("0").parse().unwrap_or(0);
            Some(sign * (hours * 3600 + mins * 60))
        };
        offset().unwrap_or(0)
    });
    *OFFSET
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    ((if m <= 2 { y + 1 } else { y }), m as u32, d as u32)
}

fn format_time(time: SystemTime) -> String {
    let secs = match time.duration_since(SystemTime::UNIX_EPOCH) {
        Ok(duration) => duration.as_secs() as i64,
        Err(_) => return "—".into(),
    };
    let local = secs + local_offset();
    let days = local.div_euclid(86_400);
    let rem = local.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02}",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

pub fn is_image(path: &Path) -> bool {
    let ext = path.extension().and_then(|ext| ext.to_str()).unwrap_or("").to_ascii_lowercase();
    matches!(
        ext.as_str(),
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "ico" | "avif" | "tif" | "tiff" | "svg" | "qoi"
    )
}

pub fn search(base: &Path, show_hidden: bool, query: &str, limit: usize) -> (Vec<PathBuf>, bool) {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return (Vec::new(), false);
    }
    let mut found = Vec::new();
    let mut stack = vec![base.to_path_buf()];
    let mut visited = 0usize;
    let mut truncated = false;
    while let Some(dir) = stack.pop() {
        let Ok(iter) = fs::read_dir(&dir) else { continue };
        for item in iter {
            let Ok(item) = item else { continue };
            visited += 1;
            if visited > 60_000 {
                truncated = true;
                break;
            }
            let raw_name = item.file_name().to_string_lossy().into_owned();
            if !show_hidden && raw_name.starts_with('.') {
                continue;
            }
            let path = item.path();
            let Ok(file_type) = item.file_type() else { continue };
            let rel = path
                .strip_prefix(base)
                .unwrap_or(&path)
                .to_string_lossy()
                .to_lowercase();
            if rel.contains(&needle) {
                found.push(path.clone());
                if found.len() >= limit {
                    truncated = true;
                    break;
                }
            }
            if file_type.is_dir() {
                stack.push(path);
            }
        }
        if truncated {
            break;
        }
    }
    (found, truncated)
}

pub fn move_path(src: &Path, dst: &Path, overwrite: bool) -> io::Result<()> {
    // 自己搬到自己身上会把东西弄丢，直接当作搬好了喵~
    if same_file(src, dst) {
        return Ok(());
    }
    let src_meta = fs::symlink_metadata(src)?;
    let src_is_dir = src_meta.is_dir() && !src_meta.file_type().is_symlink();
    if src_is_dir && dst.starts_with(src) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "不能把文件夹搬进它自己"));
    }
    let dst_meta = fs::symlink_metadata(dst).ok();
    if let Some(meta) = &dst_meta {
        if !overwrite {
            return Err(io::Error::new(io::ErrorKind::AlreadyExists, "目标已存在"));
        }
        let dst_is_dir = meta.is_dir() && !meta.file_type().is_symlink();
        if src_is_dir != dst_is_dir {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "同名项类型不一样，不能硬盖喵"));
        }
        if src_is_dir {
            // 文件夹碰文件夹：合并过去，不删对面独有的东西喵~
            copy_path(src, dst, true)?;
            return remove_path(src);
        }
    }
    match fs::rename(src, dst) {
        Ok(()) => Ok(()),
        Err(err) if matches!(err.kind(), io::ErrorKind::PermissionDenied | io::ErrorKind::NotFound) => Err(err),
        Err(_) => {
            // 跨文件系统的时候就先抱起来再放下喵~ 复制成功才敢删原来的
            copy_path(src, dst, true)?;
            remove_path(src)
        }
    }
}


pub struct Summary {
    pub files: usize,
    pub dirs: usize,
    pub links: usize,
    pub bytes: u64,
    pub missing: usize,
}

pub fn summarize(paths: &[PathBuf]) -> Summary {
    let mut summary = Summary {
        files: 0,
        dirs: 0,
        links: 0,
        bytes: 0,
        missing: 0,
    };
    let mut stack: Vec<PathBuf> = Vec::new();
    for path in paths {
        let Ok(meta) = fs::symlink_metadata(path) else {
            summary.missing += 1;
            continue;
        };
        let file_type = meta.file_type();
        if file_type.is_symlink() {
            summary.links += 1;
            summary.bytes += meta.len();
        } else if file_type.is_dir() {
            summary.dirs += 1;
            stack.push(path.clone());
        } else {
            summary.files += 1;
            summary.bytes += meta.len();
        }
    }
    while let Some(dir) = stack.pop() {
        let Ok(iter) = fs::read_dir(&dir) else { continue };
        for item in iter {
            let Ok(item) = item else { continue };
            let Ok(meta) = fs::symlink_metadata(item.path()) else { continue };
            let file_type = meta.file_type();
            if file_type.is_symlink() {
                summary.links += 1;
                summary.bytes += meta.len();
            } else if file_type.is_dir() {
                summary.dirs += 1;
                stack.push(item.path());
            } else {
                summary.files += 1;
                summary.bytes += meta.len();
            }
        }
    }
    summary
}

#[derive(Clone)]
pub struct GitFile {
    pub code: String,
    pub abs: PathBuf,
}

#[derive(Clone)]
pub struct GitStatus {
    pub branch: String,
    pub ahead: usize,
    pub behind: usize,
    pub staged: usize,
    pub unstaged: usize,
    pub untracked: usize,
    pub conflicts: usize,
    pub files: Vec<GitFile>,
}

impl GitStatus {
    pub fn dirty(&self) -> bool {
        self.staged + self.unstaged + self.untracked + self.conflicts > 0
    }

    pub fn badge(&self) -> String {
        let mut text = format!("\u{e0a0} {}", self.branch);
        if self.dirty() {
            text.push_str(" *");
        }
        if self.ahead > 0 {
            text.push_str(&format!(" ↑{}", self.ahead));
        }
        if self.behind > 0 {
            text.push_str(&format!(" ↓{}", self.behind));
        }
        text
    }
}

// 往上找 .git 小旗子，找到就是仓库啦喵~
pub fn git_root(dir: &Path) -> Option<PathBuf> {
    let mut current = Some(dir);
    while let Some(path) = current {
        if path.join(".git").exists() {
            return Some(path.to_path_buf());
        }
        current = path.parent();
    }
    None
}

// 把 git 状态整理成两张小表：改了哪些文件、哪些文件夹里藏着改动
#[derive(Default)]
pub struct GitMarks {
    pub files: HashMap<PathBuf, String>,
    pub dirs: HashSet<PathBuf>,
}

impl GitMarks {
    pub fn build(root: &Path, status: &GitStatus) -> Self {
        let mut marks = GitMarks::default();
        for file in &status.files {
            marks.files.entry(file.abs.clone()).or_insert_with(|| file.code.clone());
            let mut parent = file.abs.parent();
            while let Some(dir) = parent {
                if !marks.dirs.insert(dir.to_path_buf()) {
                    break;
                }
                if dir == root {
                    break;
                }
                parent = dir.parent();
            }
        }
        marks
    }

    pub fn code_for(&self, entry: &Entry) -> Option<String> {
        if let Some(code) = self.files.get(&entry.path) {
            return Some(code.clone());
        }
        if entry.is_dir && self.dirs.contains(&entry.path) {
            return Some("•".to_string());
        }
        None
    }
}

pub fn git_status(dir: &Path) -> Option<GitStatus> {
    let root = git_root(dir)?;
    let output = std::process::Command::new("git")
        .args(["--no-optional-locks", "-C"])
        .arg(dir)
        .args(["status", "--porcelain=v1", "--branch", "--untracked-files=normal"])
        .env("LC_ALL", "C")
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let mut status = GitStatus {
        branch: "HEAD".into(),
        ahead: 0,
        behind: 0,
        staged: 0,
        unstaged: 0,
        untracked: 0,
        conflicts: 0,
        files: Vec::new(),
    };
    for line in text.lines() {
        if let Some(head) = line.strip_prefix("## ") {
            let head = head.trim();
            if let Some(name) = head.strip_prefix("No commits yet on ") {
                status.branch = name.trim().to_string();
            } else if head.starts_with("HEAD (no branch)") {
                status.branch = "detached".into();
            } else {
                status.branch = head.split("...").next().unwrap_or(head).trim().to_string();
                if let Some(position) = head.find("ahead ") {
                    let digits: String = head[position + 6..].chars().take_while(char::is_ascii_digit).collect();
                    status.ahead = digits.parse().unwrap_or(0);
                }
                if let Some(position) = head.find("behind ") {
                    let digits: String = head[position + 7..].chars().take_while(char::is_ascii_digit).collect();
                    status.behind = digits.parse().unwrap_or(0);
                }
            }
            continue;
        }
        if line.len() < 3 {
            continue;
        }
        let code = line[..2].to_string();
        if code == "!!" {
            continue;
        }
        let path = line[3..].to_string();
        let target = path.split(" -> ").last().unwrap_or(&path).trim_matches('"');
        let abs = root.join(target);
        let staged = line.as_bytes()[0] != b' ' && line.as_bytes()[0] != b'?';
        let unstaged = line.as_bytes()[1] != b' ' && line.as_bytes()[1] != b'?';
        let conflict = matches!(code.as_str(), "UU" | "AA" | "DD" | "AU" | "UA" | "DU" | "UD");
        if code == "??" {
            status.untracked += 1;
        } else if conflict {
            status.conflicts += 1;
        } else {
            if staged {
                status.staged += 1;
            }
            if unstaged {
                status.unstaged += 1;
            }
        }
        if status.files.len() < 400 {
            status.files.push(GitFile { code, abs });
        }
    }
    Some(status)
}
