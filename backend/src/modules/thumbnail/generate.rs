use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use tokio::process::Command;
use tracing::warn;

use crate::core::error::AppError;

use super::{BANNER_HEIGHT, Variant};

#[derive(Debug)]
pub(super) enum GenerationError {
    Timeout,
    Transient(String),
    NoOutput,
    Failure(String),
}

impl GenerationError {
    pub(super) fn is_transient(&self) -> bool {
        matches!(self, Self::Timeout | Self::Transient(_))
    }

    pub(super) fn message(&self) -> String {
        match self {
            Self::Timeout => "thumbnail generation timed out".to_string(),
            Self::Transient(message) => message.clone(),
            Self::NoOutput => "thumbnail generation produced no output".to_string(),
            Self::Failure(message) => message.clone(),
        }
    }
}

impl From<GenerationError> for AppError {
    fn from(err: GenerationError) -> Self {
        AppError::Unavailable(err.message())
    }
}

pub(super) async fn render(
    variant: Variant,
    source: &Path,
    output: &Path,
    seek: &str,
    width: u32,
    timeout: Duration,
) -> Result<(), GenerationError> {
    run(variant, source, output, seek, width, timeout).await?;
    verify(output).await
}

async fn run(
    variant: Variant,
    source: &Path,
    output: &Path,
    seek: &str,
    width: u32,
    timeout: Duration,
) -> Result<(), GenerationError> {
    let filter = match variant {
        Variant::Thumbnail => format!("scale=min(iw\\,{width}):-2"),
        Variant::Banner => format!(
            "scale={width}:{BANNER_HEIGHT}:force_original_aspect_ratio=increase,crop={width}:{BANNER_HEIGHT}"
        ),
    };

    let mut command = Command::new("ffmpeg");
    command.args(["-y", "-loglevel", "error", "-ss", seek, "-i"]);
    command.arg(source);
    command.args(["-an", "-frames:v", "1", "-vf"]);
    command.arg(filter);
    command.args(["-q:v", "5", "-threads", "1", "-update", "1", "-f", "image2"]);
    command.arg(output);
    command.kill_on_drop(true);
    command.stdout(Stdio::null());

    let result = tokio::time::timeout(timeout, command.output())
        .await
        .map_err(|_| GenerationError::Timeout)?;
    let command_output = result.map_err(|err| {
        warn!(error = %err, "thumbnail command failed to start");
        GenerationError::Transient("thumbnail generation temporarily unavailable".to_string())
    })?;

    if !command_output.status.success() {
        let stderr = String::from_utf8_lossy(&command_output.stderr);
        let lines: Vec<&str> = stderr
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect();
        let detail = lines[lines.len().saturating_sub(4)..].join(" | ");
        return Err(GenerationError::Failure(format!(
            "thumbnail generation failed: {detail}"
        )));
    }

    Ok(())
}

async fn verify(output: &Path) -> Result<(), GenerationError> {
    let metadata = tokio::fs::metadata(output)
        .await
        .map_err(|_| GenerationError::NoOutput)?;
    if metadata.len() == 0 {
        return Err(GenerationError::NoOutput);
    }

    Ok(())
}
