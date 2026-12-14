// 文件世界的小工具箱喵~ 读取、搬运、称重都归这里管
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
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
    Link,
    Rust,
    Source,
    Config,
    Image,
    Video,
    Audio,
    Archive,
    Pdf,
    Text,
    Lock,
    Git,
    Exec,
    Generic,
}

pub fn glyph(kind: Kind) -> &'static str {
    match kind {
        Kind::Dir => "\u{f07b}",
        Kind::Link => "\u{f0c1}",
        Kind::Rust => "\u{e7a8}",
        Kind::Source => "\u{f121}",
        Kind::Config => "\u{e615}",
        Kind::Image => "\u{f1c5}",
        Kind::Video => "\u{f03d}",
        Kind::Audio => "\u{f001}",
        Kind::Archive => "\u{f1c6}",
        Kind::Pdf => "\u{f1c1}",
        Kind::Text => "\u{f15c}",
        Kind::Lock => "\u{f023}",
        Kind::Git => "\u{f1d3}",
        Kind::Exec => "\u{f489}",
        Kind::Generic => "\u{f15b}",
    }
}

pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
    pub is_symlink: bool,
    pub size: u64,
    pub modified: Option<SystemTime>,
    pub kind: Kind,
}

pub fn read_entries(
    dir: &Path,
    show_hidden: bool,
    dirs_first: bool,
    sort: SortMode,
) -> io::Result<Vec<Entry>> {
    let mut out = Vec::new();
    for item in fs::read_dir(dir)? {
        let Ok(item) = item else { continue };
        let raw_name = item.file_name().to_string_lossy().into_owned();
        if !show_hidden && raw_name.starts_with('.') {
            continue;
        }
        let name = clean(&raw_name);
        let path = item.path();
        let Ok(link_meta) = fs::symlink_metadata(&path) else { continue };
        let is_symlink = link_meta.file_type().is_symlink();
        let (is_dir, size, modified, meta) = match fs::metadata(&path) {
            Ok(meta) if !is_symlink => {
                (meta.is_dir(), meta.len(), meta.modified().ok(), Some(meta))
            }
            Ok(meta) => (meta.is_dir(), link_meta.len(), link_meta.modified().ok(), Some(meta)),
            Err(_) => (false, link_meta.len(), link_meta.modified().ok(), None),
        };
        let kind = classify(&path, is_dir, is_symlink, meta.as_ref());
        out.push(Entry { path, name, is_dir, is_symlink, size, modified, kind });
    }

    out.sort_by(|a, b| {
        if dirs_first && a.is_dir != b.is_dir {
            return b.is_dir.cmp(&a.is_dir);
        }
        let by_name = || a.name.to_lowercase().cmp(&b.name.to_lowercase());
        match sort {
            SortMode::Name => by_name(),
            SortMode::NameDesc => by_name().reverse(),
            SortMode::Size => b.size.cmp(&a.size).then_with(by_name),
            SortMode::Modified => b.modified.cmp(&a.modified).then_with(by_name),
        }
    });
    Ok(out)
}

fn classify(path: &Path, is_dir: bool, is_symlink: bool, meta: Option<&fs::Metadata>) -> Kind {
    if is_dir {
        return Kind::Dir;
    }
    if is_symlink {
        return Kind::Link;
    }
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "rs" => Kind::Rust,
        "c" | "h" | "cc" | "cpp" | "hpp" | "go" | "js" | "mjs" | "ts" | "tsx" | "jsx" | "py"
        | "rb" | "lua" | "java" | "kt" | "swift" | "zig" => Kind::Source,
        "toml" | "yaml" | "yml" | "json" | "ini" | "conf" | "cfg" => Kind::Config,
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "bmp" | "ico" | "avif" => Kind::Image,
        "mp4" | "mkv" | "mov" | "webm" | "avi" | "flv" => Kind::Video,
        "mp3" | "flac" | "wav" | "ogg" | "m4a" | "opus" => Kind::Audio,
        "zip" | "tar" | "gz" | "xz" | "zst" | "7z" | "rar" | "bz2" => Kind::Archive,
        "pdf" => Kind::Pdf,
        "md" | "txt" | "log" | "rst" | "org" => Kind::Text,
        "lock" => Kind::Lock,
        "gitignore" | "gitattributes" | "gitmodules" => Kind::Git,
        "sh" | "bash" | "zsh" | "fish" | "exe" | "bin" => Kind::Exec,
        _ => {
            if meta.is_some_and(executable) {
                Kind::Exec
            } else if path.file_name().is_some_and(|n| n == ".gitignore") {
                Kind::Git
            } else {
                Kind::Generic
            }
        }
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

pub fn unique_path(dest: &Path) -> PathBuf {
    if !lexists(dest) {
        return dest.to_path_buf();
    }
    let parent = dest.parent().unwrap_or(Path::new(""));
    let stem = dest.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "file".into());
    let ext = dest.extension().map(|e| e.to_string_lossy().into_owned());
    for i in 2..10_000 {
        let name = match &ext {
            Some(ext) => format!("{stem} ({i}).{ext}"),
            None => format!("{stem} ({i})"),
        };
        let candidate = parent.join(name);
        if !lexists(&candidate) {
            return candidate;
        }
    }
    dest.to_path_buf()
}

pub fn copy_path(src: &Path, dst: &Path, overwrite: bool) -> io::Result<()> {
    let meta = fs::symlink_metadata(src)?;
    if meta.file_type().is_symlink() {
        if lexists(dst) {
            if !overwrite {
                return Err(io::Error::new(io::ErrorKind::AlreadyExists, "目标已存在"));
            }
            remove_path(dst)?;
        }
        let target = fs::read_link(src)?;
        #[cfg(unix)]
        std::os::unix::fs::symlink(target, dst)?;
        #[cfg(not(unix))]
        return Err(io::Error::new(io::ErrorKind::Unsupported, "此平台暂不支持复制符号链接"));
        return Ok(());
    }
    if meta.is_dir() {
        if dst.starts_with(src) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "不能把文件夹搬进它自己"));
        }
        if lexists(dst) {
            if !overwrite {
                return Err(io::Error::new(io::ErrorKind::AlreadyExists, "目标已存在"));
            }
            remove_path(dst)?;
        }
        fs::create_dir_all(dst)?;
        for item in fs::read_dir(src)? {
            let item = item?;
            copy_path(&item.path(), &dst.join(item.file_name()), true)?;
        }
        return Ok(());
    }
    if lexists(dst) {
        if !overwrite {
            return Err(io::Error::new(io::ErrorKind::AlreadyExists, "目标已存在"));
        }
        remove_path(dst)?;
    }
    fs::copy(src, dst)?;
    Ok(())
}

pub struct Info {
    pub name: String,
    pub kind: String,
    pub is_dir: bool,
    pub is_symlink: bool,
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
        is_dir: meta.is_dir(),
        is_symlink,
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

fn format_time(time: SystemTime) -> String {
    let secs = match time.duration_since(SystemTime::UNIX_EPOCH) {
        Ok(duration) => duration.as_secs(),
        Err(_) => return "—".into(),
    };
    let output = std::process::Command::new("date")
        .arg("-d")
        .arg(format!("@{secs}"))
        .arg("+%Y-%m-%d %H:%M:%S")
        .output();
    match output {
        Ok(output) if output.status.success() => String::from_utf8_lossy(&output.stdout).trim().to_string(),
        _ => format!("@{secs}"),
    }
}

pub fn move_path(src: &Path, dst: &Path, overwrite: bool) -> io::Result<()> {
    if lexists(dst) {
        if !overwrite {
            return Err(io::Error::new(io::ErrorKind::AlreadyExists, "目标已存在"));
        }
        remove_path(dst)?;
    }
    match fs::rename(src, dst) {
        Ok(()) => Ok(()),
        Err(err) if matches!(err.kind(), io::ErrorKind::PermissionDenied | io::ErrorKind::NotFound) => Err(err),
        Err(_) => {
            // 跨文件系统的时候就先抱起来再放下喵~
            copy_path(src, dst, true)?;
            remove_path(src)
        }
    }
}

