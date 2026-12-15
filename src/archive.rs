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
    } else if name.ends_with(".zip") || name.ends_with(".jar") {
        ArchiveKind::Zip
    } else if name.ends_with(".7z") {
        ArchiveKind::SevenZ
    } else if name.ends_with(".rar") {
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
        ".zip", ".jar", ".7z", ".rar", ".gz", ".xz", ".bz2", ".zst",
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

pub fn extract(path: &Path, dest_parent: &Path) -> Result<PathBuf, String> {
    let kind = detect(path).ok_or_else(|| "不是认识的压缩包喵".to_string())?;
    if matches!(kind, ArchiveKind::Gz | ArchiveKind::Xz | ArchiveKind::Bz2 | ArchiveKind::Zst) {
        return extract_single(path, dest_parent, kind);
    }
    let out_dir = fsx::unique_path(&dest_parent.join(archive_stem(path)));
    fs::create_dir_all(&out_dir).map_err(|err| format!("建解压目录失败：{err}"))?;
    let result = match kind {
        ArchiveKind::Tar => {
            let mut cmd = Command::new("tar");
            cmd.arg("-xf").arg(path).arg("-C").arg(&out_dir);
            run(&mut cmd, "tar")
        }
        ArchiveKind::TarGz => {
            let mut cmd = Command::new("tar");
            cmd.arg("-xzf").arg(path).arg("-C").arg(&out_dir);
            run(&mut cmd, "tar")
        }
        ArchiveKind::TarBz2 => {
            let mut cmd = Command::new("tar");
            cmd.arg("-xjf").arg(path).arg("-C").arg(&out_dir);
            run(&mut cmd, "tar")
        }
        ArchiveKind::TarXz => {
            let mut cmd = Command::new("tar");
            cmd.arg("-xJf").arg(path).arg("-C").arg(&out_dir);
            run(&mut cmd, "tar")
        }
        ArchiveKind::TarZst => {
            let mut cmd = Command::new("tar");
            cmd.arg("--zstd").arg("-xf").arg(path).arg("-C").arg(&out_dir);
            run(&mut cmd, "tar")
        }
        ArchiveKind::Zip => {
            let mut cmd = Command::new("unzip");
            cmd.arg("-q").arg("-o").arg(path).arg("-d").arg(&out_dir);
            run(&mut cmd, "unzip")
        }
        ArchiveKind::SevenZ | ArchiveKind::Rar => {
            if tool_exists("7z") || tool_exists("7zz") {
                let tool = if tool_exists("7z") { "7z" } else { "7zz" };
                let mut out_arg = OsString::from("-o");
                out_arg.push(&out_dir);
                let mut cmd = Command::new(tool);
                cmd.arg("x").arg("-y").arg(out_arg).arg(path);
                run(&mut cmd, tool)
            } else if kind == ArchiveKind::Rar && tool_exists("unrar") {
                let mut cmd = Command::new("unrar");
                cmd.arg("x").arg("-o+").arg(path).arg(&out_dir);
                run(&mut cmd, "unrar")
            } else {
                Err("系统里没有 7z / unrar，装一个再试试喵".into())
            }
        }
        ArchiveKind::Gz | ArchiveKind::Xz | ArchiveKind::Bz2 | ArchiveKind::Zst => unreachable!(),
    };
    if let Err(err) = result {
        let _ = fs::remove_dir_all(&out_dir);
        return Err(err);
    }
    Ok(out_dir)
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

fn extract_single(path: &Path, dest_parent: &Path, kind: ArchiveKind) -> Result<PathBuf, String> {
    let target = fsx::unique_path(&dest_parent.join(single_output_name(path)));
    let file = File::create(&target).map_err(|err| format!("创建文件失败：{err}"))?;
    let (tool, flag) = match kind {
        ArchiveKind::Gz => ("gzip", "-dc"),
        ArchiveKind::Xz => ("xz", "-dc"),
        ArchiveKind::Bz2 => ("bzip2", "-dc"),
        _ => ("zstd", "-dc"),
    };
    let mut cmd = Command::new(tool);
    cmd.arg(flag).arg(path).stdout(Stdio::from(file)).stderr(Stdio::piped());
    if let Err(err) = run(&mut cmd, tool) {
        let _ = fs::remove_file(&target);
        return Err(err);
    }
    Ok(target)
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
