use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::UNIX_EPOCH;

use sha2::{Digest, Sha256};
use tokio::sync::{Mutex, Semaphore};

use crate::state::AppState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TranscodeMode {
    Video,
    Audio,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ProbeInfo {
    hard_video: bool,
    hard_audio: bool,
}

type VerdictKey = (PathBuf, u128, u64);

static VERDICTS: OnceLock<Mutex<HashMap<VerdictKey, Option<TranscodeMode>>>> = OnceLock::new();
static IN_PROGRESS: OnceLock<Mutex<HashSet<PathBuf>>> = OnceLock::new();
static GENERATION_SEMAPHORE: OnceLock<Arc<Semaphore>> = OnceLock::new();

pub(super) async fn served_media(
    state: &AppState,
    source: &Path,
    modified_nanos: u128,
    size: u64,
) -> (PathBuf, u64, u128) {
    let dir = transcode_dir(&state.config().thumb_cache_dir);
    let target = transcode_path(&dir, source, modified_nanos, size);
    if let Ok(metadata) = tokio::fs::metadata(&target).await
        && metadata.is_file()
        && metadata.len() > 0
    {
        let transcoded_modified = metadata
            .modified()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        return (target, metadata.len(), transcoded_modified);
    }

    maybe_spawn_generation(dir, source.to_path_buf(), target, modified_nanos, size).await;
    (source.to_path_buf(), size, modified_nanos)
}

fn transcode_dir(thumb_cache_dir: &Path) -> PathBuf {
    let parent = thumb_cache_dir
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    parent.join("transcoded")
}

fn transcode_path(dir: &Path, source: &Path, modified_nanos: u128, size: u64) -> PathBuf {
    let digest =
        Sha256::digest(format!("{}|{modified_nanos}|{size}", source.to_string_lossy()).as_bytes());
    let mut key = String::with_capacity(64);
    let bytes: &[u8] = digest.as_ref();
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(key, "{byte:02x}");
    }
    dir.join(format!("{key}.mp4"))
}

async fn maybe_spawn_generation(
    dir: PathBuf,
    source: PathBuf,
    target: PathBuf,
    modified_nanos: u128,
    size: u64,
) {
    let key: VerdictKey = (source.clone(), modified_nanos, size);
    let verdicts = VERDICTS.get_or_init(|| Mutex::new(HashMap::new()));
    let mode = {
        let mut guard = verdicts.lock().await;
        if let Some(cached) = guard.get(&key) {
            *cached
        } else {
            let probed = probe(&source).await;
            let mode = probed.and_then(select_mode);
            guard.insert(key, mode);
            mode
        }
    };
    let Some(mode) = mode else {
        return;
    };

    let in_progress = IN_PROGRESS.get_or_init(|| Mutex::new(HashSet::new()));
    {
        let mut guard = in_progress.lock().await;
        if !guard.insert(target.clone()) {
            return;
        }
    }

    tokio::spawn(async move {
        let semaphore = GENERATION_SEMAPHORE.get_or_init(|| Arc::new(Semaphore::new(1)));
        let _permit = semaphore.acquire().await;
        match generate(&source, &target, mode).await {
            Ok(()) => {
                tracing::info!(source = %source.display(), target = %target.display(), "transcode ready");
            }
            Err(error) => {
                tracing::warn!(source = %source.display(), error = %error, "transcode generation failed");
            }
        }
        if let Ok(mut guard) = in_progress.try_lock() {
            guard.remove(&target);
        }
        let _ = dir;
    });
}

fn select_mode(info: ProbeInfo) -> Option<TranscodeMode> {
    if info.hard_video {
        Some(TranscodeMode::Video)
    } else if info.hard_audio {
        Some(TranscodeMode::Audio)
    } else {
        None
    }
}

async fn probe(source: &Path) -> Option<ProbeInfo> {
    let output = tokio::time::timeout(
        std::time::Duration::from_secs(10),
        tokio::process::Command::new("ffprobe")
            .args([
                "-v",
                "error",
                "-show_entries",
                "stream=codec_type,codec_name,width,height,pix_fmt,avg_frame_rate,r_frame_rate",
                "-of",
                "json",
            ])
            .arg(source)
            .output(),
    )
    .await
    .ok()?
    .ok()?;
    if !output.status.success() {
        return None;
    }
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).ok()?;
    Some(classify(&value))
}

fn classify(value: &serde_json::Value) -> ProbeInfo {
    let mut info = ProbeInfo {
        hard_video: false,
        hard_audio: false,
    };
    let Some(streams) = value.get("streams").and_then(|streams| streams.as_array()) else {
        return info;
    };
    for stream in streams {
        let codec = stream
            .get("codec_name")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let codec_type = stream
            .get("codec_type")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if codec_type == "audio" {
            if matches!(codec, "dts" | "truehd") {
                info.hard_audio = true;
            }
            continue;
        }
        if codec_type != "video" {
            continue;
        }
        let width = stream.get("width").and_then(|v| v.as_u64()).unwrap_or(0);
        let height = stream.get("height").and_then(|v| v.as_u64()).unwrap_or(0);
        let pix_fmt = stream.get("pix_fmt").and_then(|v| v.as_str()).unwrap_or("");
        let fps = parse_frame_rate(stream.get("avg_frame_rate").and_then(|v| v.as_str()))
            .filter(|fps| *fps > 0.0)
            .or_else(|| parse_frame_rate(stream.get("r_frame_rate").and_then(|v| v.as_str())))
            .unwrap_or(0.0);
        if width > 1920
            || height > 1080
            || matches!(codec, "hevc" | "av1" | "vp9")
            || pix_fmt.contains("10")
            || (fps > 30.0 && width >= 1280 && height >= 720)
        {
            info.hard_video = true;
        }
    }
    info
}

fn parse_frame_rate(value: Option<&str>) -> Option<f64> {
    let value = value?;
    if let Some((num, den)) = value.split_once('/') {
        let num: f64 = num.trim().parse().ok()?;
        let den: f64 = den.trim().parse().ok()?;
        if den == 0.0 {
            return None;
        }
        return Some(num / den);
    }
    value.trim().parse::<f64>().ok()
}

async fn generate(source: &Path, target: &Path, mode: TranscodeMode) -> Result<(), String> {
    let parent = target
        .parent()
        .ok_or_else(|| "transcode target has no parent".to_string())?;
    tokio::fs::create_dir_all(parent)
        .await
        .map_err(|error| format!("failed to create transcode dir: {error}"))?;

    let stem = target
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("transcode");
    let tmp = target.with_file_name(format!("{stem}.tmp.mp4"));

    let mut command = tokio::process::Command::new("ffmpeg");
    command.args(["-y", "-v", "error", "-i"]);
    command.arg(source);
    command.args(["-map", "0:v:0", "-map", "0:a:0?"]);
    match mode {
        TranscodeMode::Video => {
            command.args([
                "-vf",
                "scale='min(1920,iw)':'min(1080,ih)':force_original_aspect_ratio=decrease:force_divisible_by=2",
                "-c:v",
                "libx264",
                "-preset",
                "veryfast",
                "-crf",
                "23",
                "-pix_fmt",
                "yuv420p",
                "-c:a",
                "aac",
                "-b:a",
                "160k",
            ]);
        }
        TranscodeMode::Audio => {
            command.args(["-c:v", "copy", "-c:a", "aac", "-b:a", "160k"]);
        }
    }
    command.args(["-movflags", "+faststart"]);
    command.arg(&tmp);
    command.kill_on_drop(true);
    command.stdout(std::process::Stdio::null());

    let output = command
        .output()
        .await
        .map_err(|error| format!("failed to start ffmpeg: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let detail = stderr.lines().last().unwrap_or("unknown ffmpeg error");
        let _ = tokio::fs::remove_file(&tmp).await;
        return Err(format!("ffmpeg failed: {detail}"));
    }

    tokio::fs::rename(&tmp, target)
        .await
        .map_err(|error| format!("failed to publish transcode: {error}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_marks_hevc_4k_as_hard_video() {
        let info = classify(&serde_json::json!({
            "streams": [{
                "codec_type": "video",
                "codec_name": "hevc",
                "width": 3840,
                "height": 2160,
                "pix_fmt": "yuv420p10le",
                "avg_frame_rate": "24000/1001"
            }]
        }));
        assert!(info.hard_video);
        assert!(!info.hard_audio);
    }

    #[test]
    fn classify_marks_plain_h264_1080p30_as_easy() {
        let info = classify(&serde_json::json!({
            "streams": [
                {
                    "codec_type": "video",
                    "codec_name": "h264",
                    "width": 1920,
                    "height": 1080,
                    "pix_fmt": "yuv420p",
                    "avg_frame_rate": "30/1"
                },
                {"codec_type": "audio", "codec_name": "aac"}
            ]
        }));
        assert!(!info.hard_video);
        assert!(!info.hard_audio);
    }

    #[test]
    fn classify_marks_dts_audio_as_hard_audio_only() {
        let info = classify(&serde_json::json!({
            "streams": [
                {
                    "codec_type": "video",
                    "codec_name": "h264",
                    "width": 1280,
                    "height": 720,
                    "pix_fmt": "yuv420p",
                    "avg_frame_rate": "24/1"
                },
                {"codec_type": "audio", "codec_name": "dts"}
            ]
        }));
        assert!(!info.hard_video);
        assert!(info.hard_audio);
    }

    #[test]
    fn classify_marks_720p60_as_hard_video() {
        let info = classify(&serde_json::json!({
            "streams": [{
                "codec_type": "video",
                "codec_name": "h264",
                "width": 1280,
                "height": 720,
                "pix_fmt": "yuv420p",
                "avg_frame_rate": "60/1"
            }]
        }));
        assert!(info.hard_video);
    }

    #[test]
    fn transcode_path_is_stable_and_changes_with_source() {
        let first = transcode_path(
            Path::new("/data/transcoded"),
            Path::new("/srv/data/a.mp4"),
            100,
            42,
        );
        let same = transcode_path(
            Path::new("/data/transcoded"),
            Path::new("/srv/data/a.mp4"),
            100,
            42,
        );
        let changed = transcode_path(
            Path::new("/data/transcoded"),
            Path::new("/srv/data/a.mp4"),
            100,
            43,
        );
        assert_eq!(first, same);
        assert_ne!(first, changed);
        assert_eq!(first.extension().and_then(|ext| ext.to_str()), Some("mp4"));
    }
}
