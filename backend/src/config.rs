use std::net::SocketAddr;
use std::path::PathBuf;
use std::str::FromStr;
use std::time::Duration;

use anyhow::{Context, Result, bail};

const DEFAULT_BIND_ADDR: &str = "0.0.0.0:8080";
const DEFAULT_DATABASE_URL: &str = "sqlite:///data/library.db?mode=rwc";
const DEFAULT_THUMB_CACHE_DIR: &str = "/data/thumbnails";
const DEFAULT_IMPORT_ON_STARTUP: bool = true;
const DEFAULT_WATCH_LIBRARY: bool = true;
const DEFAULT_CLEAR_THUMB_CACHE_ON_IMPORT: bool = true;
const DEFAULT_THUMB_WIDTH: u32 = 320;
const DEFAULT_THUMB_CACHE_MB: u64 = 512;
const DEFAULT_THUMB_CONCURRENCY: usize = 2;
const DEFAULT_THUMB_TIMEOUT_SECS: u64 = 15;

const THUMB_WIDTH_RANGE: std::ops::RangeInclusive<u32> = 64..=1024;
const THUMB_CACHE_MB_RANGE: std::ops::RangeInclusive<u64> = 1..=10240;
const THUMB_CONCURRENCY_RANGE: std::ops::RangeInclusive<usize> = 1..=8;

#[derive(Debug, Clone)]
pub struct Config {
    pub bind_addr: SocketAddr,
    pub database_url: String,
    pub thumb_cache_dir: PathBuf,
    pub scan_root: PathBuf,
    pub import_on_startup: bool,
    pub watch_library: bool,
    pub clear_thumb_cache_on_import: bool,
    pub thumb_width: u32,
    pub thumb_cache_limit_bytes: u64,
    pub thumb_concurrency: usize,
    pub thumb_timeout: Duration,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let config = Self::from_lookup(|name| std::env::var(name).ok())?;
        std::fs::create_dir_all(&config.thumb_cache_dir).with_context(|| {
            format!(
                "failed to create THUMB_CACHE_DIR {}",
                config.thumb_cache_dir.display()
            )
        })?;
        Ok(config)
    }

    fn from_lookup<F>(lookup: F) -> Result<Self>
    where
        F: Fn(&str) -> Option<String>,
    {
        let bind_addr_raw = string_var(&lookup, "BIND_ADDR", DEFAULT_BIND_ADDR);
        let bind_addr = SocketAddr::from_str(&bind_addr_raw).with_context(|| {
            format!("BIND_ADDR must be a socket address, got {bind_addr_raw:?}")
        })?;

        let thumb_width = number_var(&lookup, "THUMB_WIDTH", DEFAULT_THUMB_WIDTH)?;
        if !THUMB_WIDTH_RANGE.contains(&thumb_width) {
            bail!(
                "THUMB_WIDTH must be between {} and {}, got {thumb_width}",
                THUMB_WIDTH_RANGE.start(),
                THUMB_WIDTH_RANGE.end()
            );
        }

        let thumb_cache_mb = number_var(&lookup, "THUMB_CACHE_MB", DEFAULT_THUMB_CACHE_MB)?;
        if !THUMB_CACHE_MB_RANGE.contains(&thumb_cache_mb) {
            bail!(
                "THUMB_CACHE_MB must be between {} and {}, got {thumb_cache_mb}",
                THUMB_CACHE_MB_RANGE.start(),
                THUMB_CACHE_MB_RANGE.end()
            );
        }

        let thumb_concurrency =
            number_var(&lookup, "THUMB_CONCURRENCY", DEFAULT_THUMB_CONCURRENCY)?;
        if !THUMB_CONCURRENCY_RANGE.contains(&thumb_concurrency) {
            bail!(
                "THUMB_CONCURRENCY must be between {} and {}, got {thumb_concurrency}",
                THUMB_CONCURRENCY_RANGE.start(),
                THUMB_CONCURRENCY_RANGE.end()
            );
        }

        let thumb_timeout_secs =
            number_var(&lookup, "THUMB_TIMEOUT_SECS", DEFAULT_THUMB_TIMEOUT_SECS)?;
        if thumb_timeout_secs == 0 {
            bail!("THUMB_TIMEOUT_SECS must be greater than 0, got 0");
        }

        let scan_root_raw = string_var(&lookup, "SCAN_ROOT", "");
        if scan_root_raw.is_empty() {
            bail!("SCAN_ROOT is required and must not be empty");
        }

        Ok(Self {
            bind_addr,
            database_url: string_var(&lookup, "DATABASE_URL", DEFAULT_DATABASE_URL),
            thumb_cache_dir: PathBuf::from(string_var(
                &lookup,
                "THUMB_CACHE_DIR",
                DEFAULT_THUMB_CACHE_DIR,
            )),
            scan_root: PathBuf::from(scan_root_raw),
            import_on_startup: bool_var(&lookup, "IMPORT_ON_STARTUP", DEFAULT_IMPORT_ON_STARTUP)?,
            watch_library: bool_var(&lookup, "WATCH_LIBRARY", DEFAULT_WATCH_LIBRARY)?,
            clear_thumb_cache_on_import: bool_var(
                &lookup,
                "CLEAR_THUMB_CACHE_ON_IMPORT",
                DEFAULT_CLEAR_THUMB_CACHE_ON_IMPORT,
            )?,
            thumb_width,
            thumb_cache_limit_bytes: thumb_cache_mb * 1024 * 1024,
            thumb_concurrency,
            thumb_timeout: Duration::from_secs(thumb_timeout_secs),
        })
    }
}

fn string_var<F>(lookup: &F, name: &str, default: &str) -> String
where
    F: Fn(&str) -> Option<String>,
{
    lookup(name)
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| default.to_string())
}

fn number_var<T, F>(lookup: &F, name: &str, default: T) -> Result<T>
where
    T: FromStr,
    T::Err: std::fmt::Display,
    F: Fn(&str) -> Option<String>,
{
    match lookup(name)
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    {
        Some(raw) => raw
            .parse::<T>()
            .map_err(|err| anyhow::anyhow!("{name} must be a valid number, got {raw:?}: {err}")),
        None => Ok(default),
    }
}

fn bool_var<F>(lookup: &F, name: &str, default: bool) -> Result<bool>
where
    F: Fn(&str) -> Option<String>,
{
    match lookup(name)
        .map(|value| value.trim().to_ascii_lowercase())
        .filter(|value| !value.is_empty())
    {
        Some(raw) => match raw.as_str() {
            "true" | "1" | "yes" => Ok(true),
            "false" | "0" | "no" => Ok(false),
            _ => bail!("{name} must be a boolean, got {raw:?}"),
        },
        None => Ok(default),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn lookup(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();
        move |name| map.get(name).cloned()
    }

    #[test]
    fn defaults_match_plan() {
        let config = Config::from_lookup(lookup(&[("SCAN_ROOT", "/srv/media")]))
            .expect("defaults should be valid");

        assert_eq!(config.bind_addr, "0.0.0.0:8080".parse().unwrap());
        assert_eq!(config.database_url, "sqlite:///data/library.db?mode=rwc");
        assert_eq!(config.thumb_cache_dir, PathBuf::from("/data/thumbnails"));
        assert_eq!(config.scan_root, PathBuf::from("/srv/media"));
        assert!(config.import_on_startup);
        assert!(config.watch_library);
        assert!(config.clear_thumb_cache_on_import);
        assert_eq!(config.thumb_width, 320);
        assert_eq!(config.thumb_cache_limit_bytes, 512 * 1024 * 1024);
        assert_eq!(config.thumb_concurrency, 2);
        assert_eq!(config.thumb_timeout, Duration::from_secs(15));
    }

    #[test]
    fn missing_or_empty_scan_root_is_rejected() {
        for pairs in [vec![], vec![("SCAN_ROOT", "")], vec![("SCAN_ROOT", "   ")]] {
            let err = Config::from_lookup(lookup(&pairs)).expect_err("SCAN_ROOT must be required");
            let message = format!("{err:#}");
            assert!(
                message.contains("SCAN_ROOT"),
                "unexpected message: {message}"
            );
        }
    }

    #[test]
    fn invalid_thumb_width_names_the_variable() {
        let err = Config::from_lookup(lookup(&[
            ("SCAN_ROOT", "/srv/media"),
            ("THUMB_WIDTH", "10"),
        ]))
        .expect_err("THUMB_WIDTH=10 must be rejected");
        let message = format!("{err:#}");

        assert!(
            message.contains("THUMB_WIDTH"),
            "unexpected message: {message}"
        );
        assert!(message.contains("64"), "unexpected message: {message}");
    }

    #[test]
    fn invalid_bind_addr_names_the_variable() {
        let err = Config::from_lookup(lookup(&[
            ("SCAN_ROOT", "/srv/media"),
            ("BIND_ADDR", "not-an-addr"),
        ]))
        .expect_err("invalid BIND_ADDR must be rejected");
        let message = format!("{err:#}");

        assert!(
            message.contains("BIND_ADDR"),
            "unexpected message: {message}"
        );
    }

    #[test]
    fn invalid_boolean_names_the_variable() {
        let err = Config::from_lookup(lookup(&[
            ("SCAN_ROOT", "/srv/media"),
            ("IMPORT_ON_STARTUP", "maybe"),
        ]))
        .expect_err("invalid IMPORT_ON_STARTUP must be rejected");
        let message = format!("{err:#}");

        assert!(
            message.contains("IMPORT_ON_STARTUP"),
            "unexpected message: {message}"
        );
    }

    #[test]
    fn overrides_are_applied() {
        let config = Config::from_lookup(lookup(&[
            ("THUMB_WIDTH", "640"),
            ("THUMB_CACHE_MB", "64"),
            ("THUMB_CONCURRENCY", "4"),
            ("THUMB_TIMEOUT_SECS", "30"),
            ("SCAN_ROOT", "/srv/media"),
            ("IMPORT_ON_STARTUP", "false"),
            ("WATCH_LIBRARY", "false"),
            ("CLEAR_THUMB_CACHE_ON_IMPORT", "0"),
        ]))
        .expect("overrides should be valid");

        assert_eq!(config.thumb_width, 640);
        assert_eq!(config.thumb_cache_limit_bytes, 64 * 1024 * 1024);
        assert_eq!(config.thumb_concurrency, 4);
        assert_eq!(config.thumb_timeout, Duration::from_secs(30));
        assert_eq!(config.scan_root, PathBuf::from("/srv/media"));
        assert!(!config.import_on_startup);
        assert!(!config.watch_library);
        assert!(!config.clear_thumb_cache_on_import);
    }
}
