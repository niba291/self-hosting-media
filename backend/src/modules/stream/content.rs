use std::fmt::Write as _;
use std::io::SeekFrom;
use std::path::Path;

use sha2::{Digest, Sha256};
use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncSeekExt, Take};

use crate::core::error::AppError;

use super::range::ByteRange;

pub(super) fn content_type(path: &Path) -> &'static str {
    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_ascii_lowercase());

    match extension.as_deref() {
        Some("mp4") => "video/mp4",
        Some("mkv") => "video/x-matroska",
        Some("webm") => "video/webm",
        Some("mov") => "video/quicktime",
        Some("avi") => "video/x-msvideo",
        Some("m4v") => "video/x-m4v",
        Some("ogv") => "video/ogg",
        Some("ts") => "video/mp2t",
        _ => "application/octet-stream",
    }
}

pub(super) fn content_disposition(name: &str) -> String {
    let mut encoded = String::with_capacity(name.len());

    for byte in name.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_' | b'~') {
            encoded.push(byte as char);
        } else {
            let _ = write!(encoded, "%{byte:02X}");
        }
    }

    format!("inline; filename*=UTF-8''{encoded}")
}

pub(super) fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "download".to_string())
}

pub(super) fn etag(path: &Path, modified_nanos: u128, size: u64) -> String {
    let digest =
        Sha256::digest(format!("{}|{modified_nanos}|{size}", path.to_string_lossy()).as_bytes());
    let bytes: &[u8] = digest.as_ref();
    let mut etag = String::with_capacity(bytes.len() * 2 + 2);
    etag.push('"');
    for byte in bytes {
        let _ = write!(etag, "{byte:02x}");
    }
    etag.push('"');
    etag
}

pub(super) fn etag_matches(value: &str, etag: &str) -> bool {
    let etag = etag.strip_prefix("W/").unwrap_or(etag);
    value.split(',').map(str::trim).any(|candidate| {
        if candidate == "*" {
            return true;
        }
        candidate.strip_prefix("W/").unwrap_or(candidate) == etag
    })
}

pub(super) async fn seek_and_take(
    mut file: File,
    range: ByteRange,
) -> Result<Take<File>, AppError> {
    file.seek(SeekFrom::Start(range.start))
        .await
        .map_err(|err| AppError::Internal(format!("failed to seek: {err}")))?;

    Ok(file.take(range.len()))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{content_disposition, content_type, etag, etag_matches};

    #[test]
    fn etag_is_quoted_and_stable() {
        let path = Path::new("/tmp/file.txt");
        let first = etag(path, 1_000, 42);
        let second = etag(path, 1_000, 42);

        assert_eq!(first, second);
        assert!(first.starts_with('"'));
        assert!(first.ends_with('"'));
        assert_eq!(first.len(), 66);
    }

    #[test]
    fn etag_changes_with_path_time_or_size() {
        let path = Path::new("/tmp/file.txt");
        let base = etag(path, 1_000, 42);

        assert_ne!(base, etag(Path::new("/tmp/other.txt"), 1_000, 42));
        assert_ne!(base, etag(path, 2_000, 42));
        assert_ne!(base, etag(path, 1_000, 43));
    }

    #[test]
    fn etag_matching_accepts_lists_weak_tags_and_star() {
        assert!(etag_matches("\"abc\"", "\"abc\""));
        assert!(etag_matches("W/\"abc\"", "\"abc\""));
        assert!(etag_matches("\"other\", \"abc\"", "\"abc\""));
        assert!(etag_matches("*", "\"abc\""));
        assert!(!etag_matches("\"other\"", "\"abc\""));
        assert!(!etag_matches("\"abcd\"", "\"abc\""));
    }

    #[test]
    fn content_types_cover_video_extensions() {
        assert_eq!(content_type(Path::new("a.mp4")), "video/mp4");
        assert_eq!(content_type(Path::new("a.MKV")), "video/x-matroska");
        assert_eq!(content_type(Path::new("a.webm")), "video/webm");
        assert_eq!(content_type(Path::new("a.mov")), "video/quicktime");
        assert_eq!(content_type(Path::new("a.avi")), "video/x-msvideo");
        assert_eq!(content_type(Path::new("a.m4v")), "video/x-m4v");
        assert_eq!(content_type(Path::new("a.ogv")), "video/ogg");
        assert_eq!(content_type(Path::new("a.ts")), "video/mp2t");
        assert_eq!(content_type(Path::new("a.bin")), "application/octet-stream");
    }

    #[test]
    fn content_disposition_percent_encodes_utf8_names() {
        assert_eq!(
            content_disposition("Frieren - 01.mp4"),
            "inline; filename*=UTF-8''Frieren%20-%2001.mp4"
        );
        assert_eq!(
            content_disposition("año.mkv"),
            "inline; filename*=UTF-8''a%C3%B1o.mkv"
        );
    }
}
