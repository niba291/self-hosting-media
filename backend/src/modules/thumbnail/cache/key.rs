use std::fmt::Write as _;
use std::path::Path;

use sha2::{Digest, Sha256};

use super::super::models::Variant;
use super::super::resolve::MediaSource;

pub(in crate::modules::thumbnail) fn cache_key(
    source: &MediaSource,
    width: u32,
    variant: Variant,
) -> String {
    let input = format!(
        "{}|{}|{}|{}|{}|{}",
        source.path.to_string_lossy(),
        source.mtime_secs,
        source.mtime_nanos,
        source.size,
        width,
        variant.as_str()
    );
    hash_key(&input)
}

pub(in crate::modules::thumbnail) fn file_etag(
    path: &Path,
    modified_nanos: u128,
    size: u64,
) -> String {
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

fn hash_key(input: &str) -> String {
    let digest = Sha256::digest(input.as_bytes());
    let bytes: &[u8] = digest.as_ref();
    let mut hex = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}
