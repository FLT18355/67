// 归档小猫爪喵~ 借用系统里的 tar / unzip / 7z 来伸缩文件
use crate::fsx;
use std::ffi::OsString;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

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

pub fn compress_targz(paths: &[PathBuf], base: &Path) -> Result<PathBuf, String> {
    if paths.is_empty() {
        return Err("没有可以压缩的东西喵".into());
    }
    if !tool_exists("tar") {
        return Err("系统里没有 tar，装一个再试试喵".into());
    }
    let name = if paths.len() == 1 {
        format!("{}.tar.gz", archive_stem(&paths[0]))
    } else {
        "bundle.tar.gz".into()
    };
    let dest = fsx::unique_path(&base.join(name));
    let mut cmd = Command::new("tar");
    cmd.arg("-czf").arg(&dest).arg("-C").arg(base).arg("--");
    let mut any = false;
    for path in paths {
        if let Some(name) = path.file_name() {
            cmd.arg(name);
            any = true;
        }
    }
    if !any {
        return Err("这些文件没有名字，压不起来喵".into());
    }
    run(&mut cmd, "tar")?;
    Ok(dest)
}
