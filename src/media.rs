// 音频小工厂喵~ 请 ffmpeg 来给歌换个小壳子
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::LazyLock;

use crate::archive::tool_exists;
use crate::fsx;

// 音乐文件的小尾巴们喵~
pub const AUDIO_EXTS: [&str; 12] = [
    "mp3", "flac", "wav", "ogg", "opus", "m4a", "aac", "wma", "aiff", "aif", "alac", "ape",
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AudioFormat {
    Mp3,
    Flac,
    Wav,
    Ogg,
    Opus,
    M4a,
    Aac,
}

impl AudioFormat {
    pub const ALL: [Self; 7] = [Self::Mp3, Self::Flac, Self::Wav, Self::Ogg, Self::Opus, Self::M4a, Self::Aac];

    pub fn label(self) -> &'static str {
        match self {
            Self::Mp3 => "mp3",
            Self::Flac => "flac",
            Self::Wav => "wav",
            Self::Ogg => "ogg",
            Self::Opus => "opus",
            Self::M4a => "m4a",
            Self::Aac => "aac",
        }
    }

    pub fn ext(self) -> &'static str {
        match self {
            Self::M4a => "m4a",
            other => other.label(),
        }
    }

    // 每一种格式的小脾气喵~
    pub fn note(self) -> &'static str {
        match self {
            Self::Mp3 => "到处都能播，体积小",
            Self::Flac => "无损，体积稍大",
            Self::Wav => "原始波形，最大最快",
            Self::Ogg => "开源好听，体积小",
            Self::Opus => "同码率下音质最好",
            Self::M4a => "苹果家常客，音质稳",
            Self::Aac => "通用压缩格式",
        }
    }

    fn codec_args(self) -> &'static [&'static str] {
        match self {
            Self::Mp3 => &["-c:a", "libmp3lame", "-q:a", "2"],
            Self::Flac => &["-c:a", "flac", "-compression_level", "8"],
            Self::Wav => &["-c:a", "pcm_s16le"],
            Self::Ogg => &["-c:a", "libvorbis", "-q:a", "5"],
            Self::Opus => &["-c:a", "libopus", "-b:a", "128k"],
            Self::M4a => &["-c:a", "aac", "-b:a", "192k"],
            Self::Aac => &["-c:a", "aac", "-b:a", "192k"],
        }
    }
}

// ffmpeg 在不在？只问一次就好啦喵~
static FFMPEG: LazyLock<bool> = LazyLock::new(|| tool_exists("ffmpeg"));

pub fn ffmpeg_available() -> bool {
    *FFMPEG
}

pub fn is_audio(path: &Path) -> bool {
    let ext = path.extension().and_then(|ext| ext.to_str()).unwrap_or("").to_ascii_lowercase();
    AUDIO_EXTS.contains(&ext.as_str())
}

pub struct ConvertReport {
    pub ok: usize,
    pub failed: Vec<String>,
    pub out: PathBuf,
    pub format: AudioFormat,
}

fn convert_one(src: &Path, dest: &Path, format: AudioFormat) -> Result<(), String> {
    let mut cmd = Command::new("ffmpeg");
    cmd.arg("-nostdin")
        .arg("-hide_banner")
        .arg("-loglevel")
        .arg("error")
        .arg("-y")
        .arg("-i")
        .arg(src)
        // 只要声音，图片和字幕先放一边喵~
        .arg("-map")
        .arg("0:a:0")
        .arg("-vn")
        .args(format.codec_args())
        .arg(dest)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    let output = cmd.output().map_err(|err| format!("叫不出 ffmpeg：{err}"))?;
    if output.status.success() {
        Ok(())
    } else {
        let text = String::from_utf8_lossy(&output.stderr);
        let line = text.lines().last().unwrap_or("未知错误").trim().to_string();
        Err(line)
    }
}

pub fn convert_all(sources: Vec<PathBuf>, base: PathBuf, format: AudioFormat) -> ConvertReport {
    let mut report = ConvertReport { ok: 0, failed: Vec::new(), out: base.clone(), format };
    for src in sources {
        let stem = src
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_else(|| "audio".into());
        let mut dest = base.join(format!("{stem}.{}", format.ext()));
        if dest == src {
            dest = base.join(format!("{stem}-转换.{}", format.ext()));
        }
        let dest = fsx::unique_path(&dest);
        match convert_one(&src, &dest, format) {
            Ok(()) => report.ok += 1,
            Err(err) => {
                report.failed.push(format!("{}: {err}", fsx::clean(&stem)));
                let _ = std::fs::remove_file(&dest);
            }
        }
    }
    report
}

// 把整件事丢到后台慢慢做，界面照样能呼吸喵~
pub fn spawn_convert(
    sources: Vec<PathBuf>,
    base: PathBuf,
    format: AudioFormat,
) -> std::sync::mpsc::Receiver<ConvertReport> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let report = convert_all(sources, base, format);
        let _ = tx.send(report);
    });
    rx
}
