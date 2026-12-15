// 归档小猫爪喵~ 借用系统里的 tar / unzip / 7z 来伸缩文件
use crate::fsx;
use std::ffi::OsString;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::LazyLock;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompressFormat {
    TarGz,
    TarXz,
    TarBz2,
    TarZst,
    Tar,
    Zip,
    SevenZ,
}

impl CompressFormat {
    pub const ALL: [Self; 7] = [
        Self::TarGz,
        Self::TarXz,
        Self::TarBz2,
        Self::TarZst,
        Self::Tar,
        Self::Zip,
        Self::SevenZ,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::TarGz => "tar.gz",
            Self::TarXz => "tar.xz",
            Self::TarBz2 => "tar.bz2",
            Self::TarZst => "tar.zst",
            Self::Tar => "tar",
            Self::Zip => "zip",
            Self::SevenZ => "7z",
        }
    }

    pub fn ext(self) -> &'static str {
        self.label()
    }

    pub fn available(self) -> bool {
        static CACHE: LazyLock<[bool; 7]> = LazyLock::new(|| {
            let tar = tool_exists("tar");
            [
                tar,
                tar,
                tar,
                tar && tool_exists("zstd"),
                tar,
                tool_exists("zip"),
                tool_exists("7z") || tool_exists("7zz"),
            ]
        });
        CACHE[self.index()]
    }

    fn index(self) -> usize {
        match self {
            Self::TarGz => 0,
            Self::TarXz => 1,
            Self::TarBz2 => 2,
            Self::TarZst => 3,
            Self::Tar => 4,
            Self::Zip => 5,
            Self::SevenZ => 6,
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Self::TarGz => "最常用，压缩快",
            Self::TarXz => "体积更小，速度慢",
            Self::TarBz2 => "老牌高压缩",
            Self::TarZst => "又快又小",
            Self::Tar => "不压缩，只打包",
            Self::Zip => "跨平台通用",
            Self::SevenZ => "高压缩，兼容 7z",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ArchiveKind {
    Tar,
    TarGz,
    TarBz2,
    TarXz,
    TarZst,
    Zip,
    SevenZ,
    Rar,
    Gz,
    Xz,
    Bz2,
    Zst,
}


pub fn detect(path: &Path) -> Option<ArchiveKind> {
    let name = path.file_name()?.to_string_lossy().to_ascii_lowercase();
    let kind = if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
        ArchiveKind::TarGz
    } else if name.ends_with(".tar.bz2") || name.ends_with(".tbz2") || name.ends_with(".tbz") {
        ArchiveKind::TarBz2
    } else if name.ends_with(".tar.xz") || name.ends_with(".txz") {
        ArchiveKind::TarXz
    } else if name.ends_with(".tar.zst") || name.ends_with(".tzst") {
        ArchiveKind::TarZst
    } else if name.ends_with(".tar") {
        ArchiveKind::Tar
    } else if name.ends_with(".zip")
        || name.ends_with(".jar")
        || name.ends_with(".war")
        || name.ends_with(".ear")
        || name.ends_with(".cbz")
    {
        ArchiveKind::Zip
    } else if name.ends_with(".7z") {
        ArchiveKind::SevenZ
    } else if name.ends_with(".rar") || name.ends_with(".cbr") {
        ArchiveKind::Rar
    } else if name.ends_with(".gz") {
        ArchiveKind::Gz
    } else if name.ends_with(".xz") {
        ArchiveKind::Xz
    } else if name.ends_with(".bz2") {
        ArchiveKind::Bz2
    } else if name.ends_with(".zst") {
        ArchiveKind::Zst
    } else {
        return None;
    };
    Some(kind)
}

pub fn is_archive(path: &Path) -> bool {
    detect(path).is_some()
}

pub fn tool_exists(tool: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|paths| {
        std::env::split_paths(&paths).any(|dir| {
            let candidate = dir.join(tool);
            candidate.is_file()
        })
    })
}

fn strip_suffix(name: &str, suffix: &str) -> String {
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(suffix) {
        name[..name.len() - suffix.len()].to_string()
    } else {
        name.to_string()
    }
}

fn archive_stem(path: &Path) -> String {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "解压文件".into());
    let lower = name.to_ascii_lowercase();
    let suffix = [
        ".tar.gz", ".tar.bz2", ".tar.xz", ".tar.zst", ".tgz", ".tbz2", ".tbz", ".txz", ".tzst", ".tar",
        ".zip", ".jar", ".war", ".ear", ".cbz", ".7z", ".rar", ".cbr", ".gz", ".xz", ".bz2", ".zst",
    ]
    .iter()
    .find(|suffix| lower.ends_with(*suffix));
    let stem = suffix.map(|suffix| strip_suffix(&name, suffix)).unwrap_or(name);
    if stem.is_empty() { "解压文件".into() } else { stem }
}

fn single_output_name(path: &Path) -> String {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    for suffix in [".gz", ".xz", ".bz2", ".zst"] {
        let candidate = strip_suffix(&name, suffix);
        if candidate != name {
            return if candidate.is_empty() { "解压文件".into() } else { candidate };
        }
    }
    "解压文件".into()
}

fn error_text(label: &str, err: impl std::fmt::Display) -> String {
    format!("{label} 启动失败：{err}")
}

fn run(cmd: &mut Command, label: &str) -> Result<(), String> {
    let output = cmd.output().map_err(|err| error_text(label, err))?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let text = if stderr.trim().is_empty() { stdout } else { stderr };
    let line = text.lines().find(|l| !l.trim().is_empty()).unwrap_or("未知错误").trim();
    let short: String = line.chars().take(100).collect();
    Err(format!("{label} 失败：{short}"))
}

fn scratch_dir(parent: &Path) -> Result<PathBuf, String> {
    fs::create_dir_all(parent).map_err(|err| format!("建解压目录失败：{err}"))?;
    for attempt in 0..100u32 {
        let path = parent.join(format!(".67-extract-{}-{attempt}", std::process::id()));
        match fs::create_dir(&path) {
            Ok(()) => return Ok(path),
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(format!("建解压目录失败：{err}")),
        }
    }
    Err("建解压目录失败：临时名字都被占了喵".into())
}

fn clear_dir(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let is_dir = entry.file_type().is_ok_and(|kind| kind.is_dir());
        if is_dir {
            let _ = fs::remove_dir_all(path);
        } else {
            let _ = fs::remove_file(path);
        }
    }
}

pub fn extract(path: &Path, dest_parent: &Path) -> Result<PathBuf, String> {
    let kind = detect(path).ok_or_else(|| "不是认识的压缩包喵".to_string())?;
    if matches!(kind, ArchiveKind::Gz | ArchiveKind::Xz | ArchiveKind::Bz2 | ArchiveKind::Zst) {
        return extract_single(path, dest_parent, kind);
    }
    let scratch = scratch_dir(dest_parent)?;
    if let Err(err) = extract_into(path, kind, &scratch) {
        let _ = fs::remove_dir_all(&scratch);
        return Err(err);
    }
    match finalize_extract(path, dest_parent, &scratch) {
        Ok(target) => Ok(target),
        Err(err) => {
            let _ = fs::remove_dir_all(&scratch);
            Err(err)
        }
    }
}

fn finalize_extract(path: &Path, dest_parent: &Path, scratch: &Path) -> Result<PathBuf, String> {
    let children: Vec<_> = fs::read_dir(scratch)
        .map_err(|err| format!("读解压目录失败：{err}"))?
        .flatten()
        .collect();
    if children.len() == 1 {
        let child = &children[0];
        let is_dir = child.file_type().is_ok_and(|kind| kind.is_dir());
        if is_dir {
            let target = fsx::unique_path(&dest_parent.join(child.file_name()));
            fs::rename(child.path(), &target).map_err(|err| format!("整理解压结果失败：{err}"))?;
            let _ = fs::remove_dir(scratch);
            return Ok(target);
        }
    }
    let target = fsx::unique_path(&dest_parent.join(archive_stem(path)));
    fs::rename(scratch, &target).map_err(|err| format!("整理解压结果失败：{err}"))?;
    Ok(target)
}

pub fn open_temp(path: &Path) -> Result<PathBuf, String> {
    let kind = detect(path).ok_or_else(|| "不是认识的压缩包喵".to_string())?;
    let base = std::env::temp_dir().join("67-archives");
    fs::create_dir_all(&base).map_err(|err| format!("建临时目录失败：{err}"))?;
    if matches!(kind, ArchiveKind::Gz | ArchiveKind::Xz | ArchiveKind::Bz2 | ArchiveKind::Zst) {
        let dir = fsx::unique_path(&base.join(archive_stem(path)));
        fs::create_dir_all(&dir).map_err(|err| format!("建临时目录失败：{err}"))?;
        return match extract_single(path, &dir, kind) {
            Ok(_) => Ok(dir),
            Err(err) => {
                let _ = fs::remove_dir_all(&dir);
                Err(err)
            }
        };
    }
    extract(path, &base)
}

fn push_candidate(
    candidates: &mut Vec<(&'static str, Vec<OsString>)>,
    tool: &'static str,
    args: Vec<OsString>,
) {
    if tool_exists(tool) {
        candidates.push((tool, args));
    }
}

fn extract_into(path: &Path, kind: ArchiveKind, out: &Path) -> Result<(), String> {
    let p: OsString = path.as_os_str().to_os_string();
    let o: OsString = out.as_os_str().to_os_string();
    let arg = OsString::from;
    let mut candidates: Vec<(&'static str, Vec<OsString>)> = Vec::new();
    match kind {
        ArchiveKind::Tar | ArchiveKind::TarGz | ArchiveKind::TarBz2 | ArchiveKind::TarXz | ArchiveKind::TarZst => {
            let flag = match kind {
                ArchiveKind::Tar => "-xf",
                ArchiveKind::TarGz => "-xzf",
                ArchiveKind::TarBz2 => "-xjf",
                ArchiveKind::TarXz => "-xJf",
                _ => "",
            };
            if kind == ArchiveKind::TarZst {
                push_candidate(&mut candidates, "tar", vec![arg("--zstd"), arg("-xf"), p.clone(), arg("-C"), o.clone()]);
            } else {
                push_candidate(&mut candidates, "tar", vec![arg(flag), p.clone(), arg("-C"), o.clone()]);
            }
            push_candidate(&mut candidates, "bsdtar", vec![arg("-xf"), p.clone(), arg("-C"), o.clone()]);
        }
        ArchiveKind::Zip => {
            push_candidate(
                &mut candidates,
                "unzip",
                vec![arg("-q"), arg("-o"), p.clone(), arg("-d"), o.clone()],
            );
            push_candidate(&mut candidates, "bsdtar", vec![arg("-xf"), p.clone(), arg("-C"), o.clone()]);
            for tool in ["7z", "7zz", "7za"] {
                let mut out_arg = OsString::from("-o");
                out_arg.push(&o);
                push_candidate(&mut candidates, tool, vec![arg("x"), arg("-y"), out_arg, p.clone()]);
            }
            push_candidate(
                &mut candidates,
                "python3",
                vec![arg("-m"), arg("zipfile"), arg("-e"), p.clone(), o.clone()],
            );
        }
        ArchiveKind::SevenZ | ArchiveKind::Rar => {
            for tool in ["7z", "7zz", "7za"] {
                let mut out_arg = OsString::from("-o");
                out_arg.push(&o);
                push_candidate(&mut candidates, tool, vec![arg("x"), arg("-y"), out_arg, p.clone()]);
            }
            if kind == ArchiveKind::Rar {
                push_candidate(&mut candidates, "unrar", vec![arg("x"), arg("-o+"), p.clone(), o.clone()]);
            }
            push_candidate(&mut candidates, "bsdtar", vec![arg("-xf"), p.clone(), arg("-C"), o.clone()]);
        }
        ArchiveKind::Gz | ArchiveKind::Xz | ArchiveKind::Bz2 | ArchiveKind::Zst => {}
    }
    let mut last = String::new();
    for (tool, args) in candidates {
        clear_dir(out);
        let mut cmd = Command::new(tool);
        cmd.args(&args);
        match run(&mut cmd, tool) {
            Ok(()) => return Ok(()),
            Err(err) => {
                if last.is_empty() {
                    last = err;
                }
            }
        }
    }
    if last.is_empty() {
        Err("系统里没有能解压它的小伙伴，装一个 tar / unzip / 7z 再试试喵".into())
    } else {
        Err(last)
    }
}

fn extract_single(path: &Path, dest_parent: &Path, kind: ArchiveKind) -> Result<PathBuf, String> {
    let target = fsx::unique_path(&dest_parent.join(single_output_name(path)));
    let p: OsString = path.as_os_str().to_os_string();
    let arg = OsString::from;
    let mut candidates: Vec<(&'static str, Vec<OsString>)> = Vec::new();
    match kind {
        ArchiveKind::Gz => {
            for tool in ["gzip", "pigz"] {
                push_candidate(&mut candidates, tool, vec![arg("-dc"), p.clone()]);
            }
            push_candidate(&mut candidates, "zcat", vec![p.clone()]);
        }
        ArchiveKind::Xz => {
            push_candidate(&mut candidates, "xz", vec![arg("-dc"), p.clone()]);
            push_candidate(&mut candidates, "xzcat", vec![p.clone()]);
        }
        ArchiveKind::Bz2 => {
            push_candidate(&mut candidates, "bzip2", vec![arg("-dc"), p.clone()]);
            push_candidate(&mut candidates, "bzcat", vec![p.clone()]);
        }
        _ => {
            push_candidate(&mut candidates, "zstd", vec![arg("-dc"), p.clone()]);
            push_candidate(&mut candidates, "unzstd", vec![arg("-c"), p.clone()]);
        }
    }
    for tool in ["bsdtar", "7z", "7zz"] {
        if tool == "bsdtar" {
            push_candidate(&mut candidates, tool, vec![arg("-xOf"), p.clone()]);
        } else {
            push_candidate(&mut candidates, tool, vec![arg("x"), arg("-so"), p.clone()]);
        }
    }
    let mut last = String::new();
    for (tool, args) in candidates {
        let file = match File::create(&target) {
            Ok(file) => file,
            Err(err) => return Err(format!("创建文件失败：{err}")),
        };
        let mut cmd = Command::new(tool);
        cmd.args(&args).stdout(Stdio::from(file));
        match run(&mut cmd, tool) {
            Ok(()) => return Ok(target),
            Err(err) => {
                let _ = fs::remove_file(&target);
                if last.is_empty() {
                    last = err;
                }
            }
        }
    }
    let _ = fs::remove_file(&target);
    if last.is_empty() {
        Err("系统里没有能解压它的工具喵".into())
    } else {
        Err(last)
    }
}

pub fn suggested_stem(paths: &[PathBuf]) -> String {
    if paths.len() == 1 {
        archive_stem(&paths[0])
    } else {
        "bundle".into()
    }
}

pub fn filename(stem: &str, format: CompressFormat) -> String {
    let mut stem = stem.trim().trim_end_matches('.').to_string();
    let suffix = format!(".{}", format.ext());
    let lower = stem.to_ascii_lowercase();
    if lower.ends_with(&suffix) {
        stem.truncate(stem.len() - suffix.len());
    }
    if stem.is_empty() {
        stem = "archive".into();
    }
    format!("{stem}{suffix}")
}

pub fn compress(
    paths: &[PathBuf],
    base: &Path,
    stem: &str,
    format: CompressFormat,
) -> Result<PathBuf, String> {
    if paths.is_empty() {
        return Err("没有可以压缩的东西喵".into());
    }
    if !format.available() {
        return Err(format!("系统里缺少 {} 需要的工具喵", format.label()));
    }
    let names: Vec<&std::ffi::OsStr> = paths.iter().filter_map(|path| path.file_name()).collect();
    if names.is_empty() {
        return Err("这些文件没有名字，压不起来喵".into());
    }
    let dest = fsx::unique_path(&base.join(filename(stem, format)));
    let result = match format {
        CompressFormat::Zip => {
            let mut cmd = Command::new("zip");
            cmd.arg("-r").arg("-q").arg("-y").arg(&dest).arg("--").args(&names);
            cmd.current_dir(base);
            run(&mut cmd, "zip")
        }
        CompressFormat::SevenZ => {
            let tool = if tool_exists("7z") { "7z" } else { "7zz" };
            let mut cmd = Command::new(tool);
            cmd.arg("a").arg("-y").arg(&dest).arg("--").args(&names);
            cmd.current_dir(base);
            run(&mut cmd, tool)
        }
        _ => {
            let flag = match format {
                CompressFormat::TarGz => "-czf",
                CompressFormat::TarXz => "-cJf",
                CompressFormat::TarBz2 => "-cjf",
                CompressFormat::TarZst => "--zstd",
                _ => "-cf",
            };
            let mut cmd = Command::new("tar");
            if format == CompressFormat::TarZst {
                cmd.arg(flag);
                cmd.arg("-cf");
            } else {
                cmd.arg(flag);
            }
            cmd.arg(&dest).arg("-C").arg(base).arg("--").args(&names);
            run(&mut cmd, "tar")
        }
    };
    if let Err(err) = result {
        let _ = fs::remove_file(&dest);
        return Err(err);
    }
    Ok(dest)
}
