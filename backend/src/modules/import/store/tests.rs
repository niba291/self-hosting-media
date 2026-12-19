use std::time::UNIX_EPOCH;

use super::prepare::probe_duration;

#[tokio::test]
async fn probe_duration_reads_generated_video() {
    let dir = std::env::temp_dir().join(format!(
        "selfhost-probe-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock should be after epoch")
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("clip.mp4");
    let generated = tokio::process::Command::new("ffmpeg")
        .args([
            "-y",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            "testsrc=duration=2:size=320x240:rate=30",
            "-c:v",
            "libx264",
            "-pix_fmt",
            "yuv420p",
        ])
        .arg(&file)
        .output()
        .await;
    let generated = match generated {
        Ok(output) if output.status.success() => output,
        _ => {
            std::fs::remove_dir_all(&dir).unwrap();
            return;
        }
    };
    assert!(generated.status.success());

    let duration = probe_duration(&file).await.expect("duration should probe");
    assert!(duration > 1.5 && duration < 2.5, "duration {duration}");

    std::fs::remove_dir_all(&dir).unwrap();
}
