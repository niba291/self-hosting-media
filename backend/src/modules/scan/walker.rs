use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::UNIX_EPOCH;

use walkdir::{DirEntry, WalkDir};

use super::inference::{self, Kind};

const VIDEO_EXTENSIONS: &[&str] = &["mp4", "mkv", "webm", "mov", "avi", "m4v", "ogv", "ts"];
const IGNORED_DIRECTORIES: &[&str] = &["@eadir", "#recycle"];
const TEMPORARY_SUFFIXES: &[&str] = &[".part", ".tmp", ".!qb"];
const PROBE_CONCURRENCY: usize = 4;

#[derive(Debug, Clone)]
pub struct ExistingFile {
    pub mtime: Option<i64>,
    pub size: Option<i64>,
    pub duration: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct FoundFile {
    pub path: String,
    pub kind: Kind,
    pub title: String,
    pub year: Option<i64>,
    pub episode_number: Option<i64>,
    pub season_number: Option<i64>,
    pub parent_path: Option<String>,
    pub duration_secs: Option<f64>,
    pub size_bytes: i64,
    pub mtime: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct FoundContainer {
    pub path: String,
    pub kind: Kind,
    pub title: String,
    pub year: Option<i64>,
}

pub struct WalkResult {
    pub files: Vec<FoundFile>,
    pub containers: Vec<FoundContainer>,
    pub errors: usize,
}

struct RawFile {
    relative: String,
    directory: String,
    absolute: PathBuf,
    mtime: Option<i64>,
    size_bytes: i64,
    duration_secs: Option<f64>,
}

pub fn walk(
    media_root: &Path,
    max_depth: usize,
    full: bool,
    existing: &HashMap<String, ExistingFile>,
    existing_containers: &HashSet<String>,
) -> WalkResult {
    let mut errors = 0usize;
    let mut raw_files = Vec::new();

    let walker = WalkDir::new(media_root)
        .max_depth(max_depth)
        .follow_links(false)
        .into_iter()
        .filter_entry(include_entry);

    for entry in walker {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                errors += 1;
                tracing::warn!(error = %error, "failed to read directory entry");
                continue;
            }
        };

        if !entry.file_type().is_file() || !is_video(entry.path()) {
            continue;
        }

        let relative = match entry.path().strip_prefix(media_root) {
            Ok(relative) => normalize(relative),
            Err(_) => {
                errors += 1;
                tracing::warn!(path = %entry.path().display(), "file outside media root");
                continue;
            }
        };

        let metadata = match entry.metadata() {
            Ok(metadata) => metadata,
            Err(error) => {
                errors += 1;
                tracing::warn!(path = relative, error = %error, "failed to read file metadata");
                continue;
            }
        };

        let mtime = metadata
            .modified()
            .ok()
            .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
            .map(|duration| duration.as_secs() as i64);
        let size_bytes = metadata.len() as i64;
        let duration_secs = if full {
            None
        } else {
            existing.get(&relative).and_then(|known| {
                if known.mtime == mtime && known.size == Some(size_bytes) {
                    known.duration
                } else {
                    None
                }
            })
        };
        let directory = parent_directory(&relative);

        raw_files.push(RawFile {
            relative,
            directory,
            absolute: entry.path().to_path_buf(),
            mtime,
            size_bytes,
            duration_secs,
        });
    }

    probe_missing_durations(&mut raw_files, &mut errors);

    let mut files = Vec::new();
    let mut containers = Vec::new();
    // Path-based series roots (`Series/Show/Season 2/...`, `anime/Show/...`):
    // every file under the root is an episode, however many there are.
    let mut rooted_groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    // Season each rooted file carries, from its path or filename marker.
    let mut rooted_seasons: HashMap<usize, Option<i64>> = HashMap::new();
    // `folders/peliculas/<movie>/…`: one movie per folder, titled by the folder.
    let mut movie_groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    // `folders/<folder>/…` files sitting directly in a one-level folder.
    let mut one_level_groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    // Shorts/videos belonging to one collection folder (e.g. every "kiriko"
    // file under folders/overwatch/kiriko/…, folders/shorts/kiriko/… or
    // folders/videos/kiriko/…) pool together and parent to a single folder
    // container, keeping each file's own kind. One card per collection.
    let mut pooled_groups: BTreeMap<String, Vec<PoolEntry>> = BTreeMap::new();
    // Everything else falls back to the legacy rule: a directory holding two
    // or more long files (or one that already was a container) is a series.
    let mut pending_groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();

    for (index, raw) in raw_files.iter().enumerate() {
        let category = inference::folder_category(&raw.directory);

        // Shorts in a named subfolder join that collection's pool; loose shorts first.
        if let Some((inference::FolderCategory::Shorts, below)) = category {
            let segments: Vec<&str> = raw
                .directory
                .split('/')
                .filter(|segment| !segment.is_empty())
                .collect();
            if below < segments.len() {
                let folder = segments[..=below].join("/");
                pooled_groups
                    .entry(inference::normalize_segment(segments[below]))
                    .or_default()
                    .push(PoolEntry {
                        index,
                        kind: Kind::Short,
                        candidate: folder,
                        force_container: false,
                    });
            } else {
                files.push(short_file(raw));
            }
            continue;
        }

        if inference::is_short_path(&raw.directory) {
            files.push(short_file(raw));
            continue;
        }

        // Explicit library folders win over every other heuristic:
        // folders/{series,anime,peliculas,videos,shorts}/…
        match category {
            // Handled above (grouped or loose shorts); kept for exhaustiveness.
            Some((inference::FolderCategory::Shorts, _)) => {
                continue;
            }
            Some((inference::FolderCategory::Videos, below)) => {
                let segments: Vec<&str> = raw
                    .directory
                    .split('/')
                    .filter(|segment| !segment.is_empty())
                    .collect();
                if below < segments.len() {
                    let folder = segments[..=below].join("/");
                    pooled_groups
                        .entry(inference::normalize_segment(segments[below]))
                        .or_default()
                        .push(PoolEntry {
                            index,
                            kind: Kind::Video,
                            candidate: folder,
                            force_container: false,
                        });
                } else {
                    files.push(video_file(raw));
                }
                continue;
            }
            Some((inference::FolderCategory::Series, below)) => {
                let segments: Vec<&str> = raw
                    .directory
                    .split('/')
                    .filter(|segment| !segment.is_empty())
                    .collect();
                if below < segments.len() {
                    let root = segments[..=below].join("/");
                    let season = inference::season_in_path(&raw.directory)
                        .map(|(_, season)| season)
                        .or_else(|| inference::season_number(&file_stem(&raw.relative)));
                    rooted_seasons.insert(index, season);
                    rooted_groups.entry(root).or_default().push(index);
                } else {
                    files.push(video_file(raw));
                }
                continue;
            }
            Some((inference::FolderCategory::Peliculas, below)) => {
                let segments: Vec<&str> = raw
                    .directory
                    .split('/')
                    .filter(|segment| !segment.is_empty())
                    .collect();
                if below < segments.len() {
                    let folder = segments[..=below].join("/");
                    movie_groups.entry(folder).or_default().push(index);
                } else {
                    files.push(movie_file(raw, None));
                }
                continue;
            }
            None => {}
        }

        // Legacy inference for paths outside the library folders. The <= 8 min
        // rule only wins for files without explicit series structure: anything
        // under a season folder, a series/anime library root, or carrying an
        // SxxExx marker is an episode, never a short card.
        let root = inference::series_root(&raw.directory, &file_stem(&raw.relative));
        if root.is_none() {
            match inference::direct_folders_layout(&raw.directory) {
                Some(inference::DirectFolder::OneLevel(folder)) => {
                    one_level_groups.entry(folder).or_default().push(index);
                    continue;
                }
                Some(inference::DirectFolder::Collection { path, key }) => {
                    let kind = if inference::standalone_kind(raw.duration_secs) == Kind::Short {
                        Kind::Short
                    } else {
                        Kind::Video
                    };
                    pooled_groups.entry(key).or_default().push(PoolEntry {
                        index,
                        kind,
                        candidate: path,
                        force_container: true,
                    });
                    continue;
                }
                Some(inference::DirectFolder::Loose) | None => {}
            }
            if inference::standalone_kind(raw.duration_secs) == Kind::Short {
                files.push(short_file(raw));
                continue;
            }
        }
        match root {
            Some((root, season)) => {
                rooted_seasons.insert(index, season);
                rooted_groups.entry(root).or_default().push(index);
            }
            None => {
                pending_groups
                    .entry(raw.directory.clone())
                    .or_default()
                    .push(index);
            }
        }
    }

    for (root, indices) in rooted_groups {
        let kind = Kind::Series;
        let name = root.rsplit('/').next().unwrap_or(root.as_str());
        containers.push(FoundContainer {
            path: root.clone(),
            kind,
            title: inference::clean_title(name),
            year: inference::detect_year(name),
        });
        for index in indices {
            let season = rooted_seasons.get(&index).copied().flatten().unwrap_or(1);
            files.push(episode_file(&raw_files[index], kind, &root, Some(season)));
        }
    }

    for (_key, entries) in pooled_groups {
        pooled_folder_files(
            &raw_files,
            entries,
            existing_containers,
            &mut containers,
            &mut files,
        );
    }

    for (folder, indices) in movie_groups {
        let name = folder.rsplit('/').next().unwrap_or(folder.as_str());
        let mut sorted = indices;
        sorted.sort_by(|left, right| {
            raw_files[*right]
                .size_bytes
                .cmp(&raw_files[*left].size_bytes)
                .then_with(|| raw_files[*left].relative.cmp(&raw_files[*right].relative))
        });
        for (position, index) in sorted.iter().enumerate() {
            let raw = &raw_files[*index];
            if position == 0 {
                let override_title = folder_title_override(name);
                files.push(movie_file(raw, override_title));
            } else {
                files.push(video_file(raw));
            }
        }
    }

    for (folder, indices) in one_level_groups {
        let name = folder.rsplit('/').next().unwrap_or(folder.as_str());
        if indices.len() == 1 {
            let raw = &raw_files[indices[0]];
            match inference::standalone_kind(raw.duration_secs) {
                Kind::Short => files.push(short_file(raw)),
                _ => files.push(movie_file(raw, folder_title_override(name))),
            }
            continue;
        }
        let all_short = indices.iter().all(|&index| {
            inference::standalone_kind(raw_files[index].duration_secs) == Kind::Short
        });
        let (title, year) = inference::title_and_year(name);
        containers.push(FoundContainer {
            path: folder.clone(),
            kind: if all_short { Kind::Short } else { Kind::Video },
            title,
            year,
        });
        for index in indices {
            let raw = &raw_files[index];
            let kind = match inference::standalone_kind(raw.duration_secs) {
                Kind::Short => Kind::Short,
                _ => Kind::Video,
            };
            files.push(standalone_file(raw, kind, Some(folder.clone())));
        }
    }

    for (directory, indices) in pending_groups {
        if !directory.is_empty() && (indices.len() >= 2 || existing_containers.contains(&directory))
        {
            let kind = Kind::Series;
            let name = directory.rsplit('/').next().unwrap_or(directory.as_str());
            containers.push(FoundContainer {
                path: directory.clone(),
                kind,
                title: inference::clean_title(name),
                year: inference::detect_year(name),
            });
            for index in indices {
                files.push(episode_file(&raw_files[index], kind, &directory, Some(1)));
            }
        } else {
            for index in indices {
                let raw = &raw_files[index];
                match inference::standalone_kind(raw.duration_secs) {
                    Kind::Short => files.push(short_file(raw)),
                    // Uncategorized loose files under `folders/` are videos;
                    // outside it they keep the historical movie default.
                    _ if raw
                        .directory
                        .split('/')
                        .next()
                        .is_some_and(|first| inference::normalize_segment(first) == "folders") =>
                    {
                        files.push(video_file(raw));
                    }
                    _ => files.push(movie_file(raw, None)),
                }
            }
        }
    }

    files.sort_by(|left, right| left.path.cmp(&right.path));
    containers.sort_by(|left, right| left.path.cmp(&right.path));

    WalkResult {
        files,
        containers,
        errors,
    }
}

fn include_entry(entry: &DirEntry) -> bool {
    if entry.depth() == 0 {
        return true;
    }

    let name = entry.file_name().to_string_lossy();
    if name.starts_with('.') {
        return false;
    }

    let lower = name.to_ascii_lowercase();
    if IGNORED_DIRECTORIES.contains(&lower.as_str()) {
        return false;
    }

    !(entry.file_type().is_file()
        && TEMPORARY_SUFFIXES
            .iter()
            .any(|suffix| lower.ends_with(suffix)))
}

fn is_video(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            VIDEO_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str())
        })
}

fn normalize(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn parent_directory(relative: &str) -> String {
    relative
        .rsplit_once('/')
        .map(|(parent, _)| parent.to_string())
        .unwrap_or_default()
}

fn file_stem(relative: &str) -> String {
    Path::new(relative)
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn folder_title_override(name: &str) -> Option<(String, Option<i64>)> {
    let (title, year) = inference::title_and_year(name);
    let generic = [
        "movie",
        "movies",
        "pelicula",
        "peliculas",
        "video",
        "videos",
        "file",
        "new",
        "misc",
    ]
    .contains(&inference::normalize_segment(name).as_str());
    if generic || title.is_empty() {
        None
    } else {
        Some((title, year))
    }
}

fn short_file(raw: &RawFile) -> FoundFile {
    let (title, year) = inference::title_and_year(&file_stem(&raw.relative));
    FoundFile {
        path: raw.relative.clone(),
        kind: Kind::Short,
        title,
        year,
        episode_number: None,
        season_number: None,
        parent_path: None,
        duration_secs: raw.duration_secs,
        size_bytes: raw.size_bytes,
        mtime: raw.mtime,
    }
}

fn movie_file(raw: &RawFile, title_override: Option<(String, Option<i64>)>) -> FoundFile {
    let (file_title, file_year) = inference::title_and_year(&file_stem(&raw.relative));
    let (title, year) = match title_override {
        Some((folder_title, folder_year)) => (folder_title, folder_year.or(file_year)),
        None => (file_title, file_year),
    };
    FoundFile {
        path: raw.relative.clone(),
        kind: Kind::Movie,
        title,
        year,
        episode_number: None,
        season_number: None,
        parent_path: None,
        duration_secs: raw.duration_secs,
        size_bytes: raw.size_bytes,
        mtime: raw.mtime,
    }
}

fn video_file(raw: &RawFile) -> FoundFile {
    let (title, year) = inference::title_and_year(&file_stem(&raw.relative));
    FoundFile {
        path: raw.relative.clone(),
        kind: Kind::Video,
        title,
        year,
        episode_number: None,
        season_number: None,
        parent_path: None,
        duration_secs: raw.duration_secs,
        size_bytes: raw.size_bytes,
        mtime: raw.mtime,
    }
}

struct PoolEntry {
    index: usize,
    kind: Kind,
    candidate: String,
    force_container: bool,
}

/// Pooled shorts/videos become children of one folder container when the
/// pool holds at least two files (or a candidate already was a container).
/// A lone pooled file stays a standalone card. The container is `video`
/// when any child is a video, else `short`; children keep their own kind.
fn pooled_folder_files(
    raw_files: &[RawFile],
    entries: Vec<PoolEntry>,
    existing_containers: &HashSet<String>,
    containers: &mut Vec<FoundContainer>,
    files: &mut Vec<FoundFile>,
) {
    let chosen = entries
        .iter()
        .map(|entry| entry.candidate.clone())
        .min_by(|left, right| {
            (!existing_containers.contains(left))
                .cmp(&!existing_containers.contains(right))
                .then_with(|| {
                    left.matches('/')
                        .count()
                        .cmp(&right.matches('/').count())
                        .then_with(|| left.cmp(right))
                })
        })
        .unwrap_or_default();
    let grouped = entries.len() >= 2
        || entries.iter().any(|entry| entry.force_container)
        || entries
            .iter()
            .any(|entry| existing_containers.contains(&entry.candidate));
    if grouped {
        let kind = if entries.iter().any(|entry| entry.kind == Kind::Video) {
            Kind::Video
        } else {
            Kind::Short
        };
        let name = chosen.rsplit('/').next().unwrap_or(chosen.as_str());
        let (title, year) = inference::title_and_year(name);
        containers.push(FoundContainer {
            path: chosen.clone(),
            kind,
            title,
            year,
        });
    }
    for entry in entries {
        files.push(standalone_file(
            &raw_files[entry.index],
            entry.kind,
            grouped.then(|| chosen.clone()),
        ));
    }
}

fn standalone_file(raw: &RawFile, kind: Kind, parent_path: Option<String>) -> FoundFile {
    let (title, year) = inference::title_and_year(&file_stem(&raw.relative));
    FoundFile {
        path: raw.relative.clone(),
        kind,
        title,
        year,
        episode_number: None,
        season_number: None,
        parent_path,
        duration_secs: raw.duration_secs,
        size_bytes: raw.size_bytes,
        mtime: raw.mtime,
    }
}

fn episode_file(
    raw: &RawFile,
    kind: Kind,
    directory: &str,
    season_number: Option<i64>,
) -> FoundFile {
    let stem = file_stem(&raw.relative);
    FoundFile {
        path: raw.relative.clone(),
        kind,
        title: inference::episode_title(&stem),
        year: inference::detect_year(&stem),
        episode_number: inference::episode_number(&stem),
        season_number: season_number
            .or_else(|| inference::season_number(&stem))
            .or(Some(1)),
        parent_path: Some(directory.to_string()),
        duration_secs: raw.duration_secs,
        size_bytes: raw.size_bytes,
        mtime: raw.mtime,
    }
}

fn probe_missing_durations(raw_files: &mut [RawFile], errors: &mut usize) {
    let pending: Vec<usize> = raw_files
        .iter()
        .enumerate()
        .filter(|(_, raw)| raw.duration_secs.is_none())
        .map(|(index, _)| index)
        .collect();
    if pending.is_empty() {
        return;
    }

    let worker_count = PROBE_CONCURRENCY.min(pending.len());
    let chunk_size = pending.len().div_ceil(worker_count);
    let mut results: Vec<(usize, Option<f64>)> = Vec::with_capacity(pending.len());

    std::thread::scope(|scope| {
        let shared: &[RawFile] = raw_files;
        let mut handles = Vec::new();
        for chunk in pending.chunks(chunk_size) {
            handles.push(scope.spawn(move || {
                chunk
                    .iter()
                    .map(|&index| (index, probe_duration(&shared[index].absolute)))
                    .collect::<Vec<(usize, Option<f64>)>>()
            }));
        }
        for handle in handles {
            match handle.join() {
                Ok(mut part) => results.append(&mut part),
                Err(error) => {
                    tracing::error!(error = ?error, "duration probe worker failed");
                }
            }
        }
    });

    for (index, duration) in results {
        if duration.is_none() {
            *errors += 1;
            tracing::warn!(
                path = raw_files[index].relative,
                "could not read video duration"
            );
        }
        raw_files[index].duration_secs = duration;
    }
}

fn probe_duration(path: &Path) -> Option<f64> {
    let output = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "csv=p=0",
        ])
        .arg(path)
        .output()
        .map_err(|error| {
            tracing::warn!(path = %path.display(), error = %error, "failed to run ffprobe");
        })
        .ok()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        tracing::warn!(
            path = %path.display(),
            status = ?output.status.code(),
            stderr = stderr.trim(),
            "ffprobe exited with an error"
        );
        return None;
    }

    let text = String::from_utf8_lossy(&output.stdout);
    let value = text.trim().parse::<f64>().ok()?;
    if value.is_finite() && value > 0.0 {
        Some(value)
    } else {
        None
    }
}
