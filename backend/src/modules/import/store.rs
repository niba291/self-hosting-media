use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use sqlx::{Sqlite, SqlitePool, Transaction};

use super::parser::{ExpandMode, LibraryDocument, LibraryItem};

const VIDEO_EXTENSIONS: &[&str] = &["mp4", "mkv", "webm", "mov", "avi", "m4v", "ogv", "ts"];

#[derive(Debug)]
pub struct PreparedItem {
    pub item: LibraryItem,
    pub available: bool,
    pub size_bytes: Option<i64>,
    pub mtime: Option<i64>,
    pub warning: Option<String>,
}

#[derive(Debug)]
pub struct PreparedImport {
    pub items: Vec<PreparedItem>,
    pub warnings: i64,
    pub expanded: i64,
}

#[derive(Debug)]
pub struct PersistOutcome {
    pub run_id: i64,
    pub found: i64,
    pub created: i64,
    pub updated: i64,
    pub removed: i64,
    pub expanded: i64,
    pub warnings: i64,
    pub errors: i64,
    pub message: Option<String>,
}

pub async fn prepare(
    document: LibraryDocument,
    base: &Path,
    existing_durations: &HashMap<String, (Option<i64>, Option<f64>)>,
) -> PreparedImport {
    let root = tokio::fs::canonicalize(base).await.ok();
    let mut source_items = document.items;
    let mut warnings = 0i64;
    let mut expanded = 0i64;

    if let Some(root) = &root {
        let outcome = expand_children(&mut source_items, root).await;
        warnings += outcome.warnings;
        expanded = outcome.expanded;
    }

    let mut items = Vec::with_capacity(source_items.len());
    let mut probe_jobs: Vec<(usize, PathBuf)> = Vec::new();
    for mut item in source_items {
        let mut available = false;
        let mut size_bytes = None;
        let mut mtime = None;
        let mut warning = None;
        let mut resolved_path: Option<PathBuf> = None;

        match &root {
            None => {
                warning = Some("library base directory is unavailable".to_string());
            }
            Some(root) => {
                let candidate = root.join(&item.path);
                resolved_path = Some(candidate.clone());
                match tokio::fs::canonicalize(&candidate).await {
                    Ok(canonical) => match tokio::fs::metadata(&canonical).await {
                        Ok(metadata) => {
                            let type_ok = if item.is_container {
                                metadata.is_dir()
                            } else {
                                metadata.is_file()
                            };
                            if !type_ok {
                                warning = Some(if item.is_container {
                                    "path is not a directory".to_string()
                                } else {
                                    "path is not a file".to_string()
                                });
                            } else {
                                available = true;
                                if !item.is_container {
                                    size_bytes = Some(metadata.len() as i64);
                                }
                                mtime = metadata
                                    .modified()
                                    .ok()
                                    .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                                    .map(|duration| duration.as_secs() as i64);
                            }
                        }
                        Err(error) => {
                            warning = Some(format!("failed to read metadata: {error}"));
                        }
                    },
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                        warning = Some("path not found".to_string());
                    }
                    Err(error) => {
                        warning = Some(format!("failed to resolve path: {error}"));
                    }
                }
            }
        }

        if available && !item.is_container && item.duration_secs.is_none() {
            if let Some((existing_mtime, existing_duration)) = existing_durations.get(&item.path)
                && *existing_mtime == mtime
                && existing_duration.is_some()
            {
                item.duration_secs = *existing_duration;
            } else if let Some(path) = &resolved_path {
                probe_jobs.push((items.len(), path.clone()));
            }
        }

        if warning.is_some() {
            warnings += 1;
        }

        items.push(PreparedItem {
            item,
            available,
            size_bytes,
            mtime,
            warning,
        });
    }

    if !probe_jobs.is_empty() {
        let mut probe_set = tokio::task::JoinSet::new();
        for (index, path) in probe_jobs {
            probe_set.spawn(async move { (index, probe_duration(&path).await) });
        }
        while let Some(Ok((index, duration))) = probe_set.join_next().await {
            if let Some(prepared_item) = items.get_mut(index) {
                prepared_item.item.duration_secs = duration;
            }
        }
    }

    PreparedImport {
        items,
        warnings,
        expanded,
    }
}

async fn probe_duration(path: &Path) -> Option<f64> {
    let output = tokio::time::timeout(
        Duration::from_secs(10),
        tokio::process::Command::new("ffprobe")
            .args([
                "-v",
                "error",
                "-show_entries",
                "format=duration:stream=duration",
                "-of",
                "csv=p=0",
            ])
            .arg(path)
            .output(),
    )
    .await
    .ok()?
    .ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.trim().parse::<f64>().ok())
        .filter(|duration| duration.is_finite() && *duration >= 0.0)
        .reduce(f64::max)
}

struct ExpansionOutcome {
    expanded: i64,
    warnings: i64,
}

async fn expand_children(items: &mut Vec<LibraryItem>, root: &Path) -> ExpansionOutcome {
    let explicit_paths: HashSet<String> = items.iter().map(|item| item.path.clone()).collect();
    let explicit_containers: HashSet<String> = items
        .iter()
        .filter(|item| item.is_container)
        .map(|item| item.path.clone())
        .collect();
    let parents_with_explicit_children: HashSet<&str> = items
        .iter()
        .filter(|item| !item.is_container)
        .filter_map(|item| item.parent_path.as_deref())
        .collect();
    let jobs: Vec<(String, Vec<String>, ExpandMode)> = items
        .iter()
        .filter_map(|item| {
            let mode = item.expand_children.or_else(|| {
                if item.is_container && !parents_with_explicit_children.contains(item.path.as_str())
                {
                    Some(ExpandMode::Recursive)
                } else {
                    None
                }
            })?;
            Some((item.path.clone(), item.tags.clone(), mode))
        })
        .collect();

    let mut used_paths = explicit_paths.clone();
    let mut generated = Vec::new();
    let mut warnings = 0i64;

    for (container_path, tags, mode) in jobs {
        let (children, unreadable) =
            scan_container(root, &container_path, mode, &explicit_containers).await;
        if unreadable {
            warnings += 1;
        }
        for child_path in children {
            if explicit_paths.contains(&child_path) || !used_paths.insert(child_path.clone()) {
                continue;
            }
            generated.push(LibraryItem {
                title: child_title(&child_path),
                path: child_path,
                is_container: false,
                expand_children: None,
                parent_path: Some(container_path.clone()),
                season_number: None,
                episode_number: None,
                year: None,
                duration_secs: None,
                description: None,
                rating_url: None,
                nsfw: false,
                tags: tags.clone(),
                poster_path: None,
                banner_path: None,
                added_at: None,
            });
        }
    }

    generated.sort_by(|left, right| left.path.cmp(&right.path));
    let expanded = generated.len() as i64;
    items.extend(generated);

    ExpansionOutcome { expanded, warnings }
}

async fn scan_container(
    root: &Path,
    container_path: &str,
    mode: ExpandMode,
    explicit_containers: &HashSet<String>,
) -> (Vec<String>, bool) {
    let candidate = root.join(container_path);
    let Ok(canonical) = tokio::fs::canonicalize(&candidate).await else {
        return (Vec::new(), false);
    };
    let Ok(metadata) = tokio::fs::metadata(&canonical).await else {
        return (Vec::new(), false);
    };
    if !metadata.is_dir() {
        return (Vec::new(), false);
    }

    let mut pending: Vec<(PathBuf, String)> = vec![(canonical.clone(), String::new())];
    let mut visited: HashSet<PathBuf> = HashSet::from([canonical]);
    let mut children = Vec::new();
    let mut unreadable = false;

    while let Some((directory, relative_dir)) = pending.pop() {
        let mut entries = match tokio::fs::read_dir(&directory).await {
            Ok(entries) => entries,
            Err(_) => {
                unreadable = true;
                continue;
            }
        };

        loop {
            let entry = match entries.next_entry().await {
                Ok(Some(entry)) => entry,
                Ok(None) => break,
                Err(_) => {
                    unreadable = true;
                    break;
                }
            };
            let file_name = entry.file_name();
            let Some(file_name) = file_name.to_str() else {
                continue;
            };
            if is_ignored_name(file_name) {
                continue;
            }
            let file_type = match entry.file_type().await {
                Ok(file_type) => file_type,
                Err(_) => {
                    unreadable = true;
                    continue;
                }
            };

            let path = entry.path();
            let is_dir = if file_type.is_symlink() {
                match tokio::fs::metadata(&path).await {
                    Ok(metadata) if metadata.is_dir() => true,
                    Ok(metadata) if metadata.is_file() => false,
                    _ => continue,
                }
            } else if file_type.is_dir() {
                true
            } else if file_type.is_file() {
                false
            } else {
                continue;
            };

            if is_dir {
                if mode == ExpandMode::Direct {
                    continue;
                }
                let child_relative = join_slash(&relative_dir, file_name);
                let child_path = join_slash(container_path, &child_relative);
                if explicit_containers.contains(&child_path) {
                    continue;
                }
                let Ok(canonical_dir) = tokio::fs::canonicalize(&path).await else {
                    continue;
                };
                if !visited.insert(canonical_dir.clone()) {
                    continue;
                }
                pending.push((canonical_dir, child_relative));
                continue;
            }

            if is_ignored_file_name(file_name) || !has_video_extension(file_name) {
                continue;
            }
            match tokio::fs::metadata(&path).await {
                Ok(metadata) if metadata.is_file() => {}
                _ => continue,
            }
            let child_relative = join_slash(&relative_dir, file_name);
            children.push(join_slash(container_path, &child_relative));
        }
    }

    children.sort();
    (children, unreadable)
}

fn join_slash(base: &str, name: &str) -> String {
    if base.is_empty() {
        name.to_string()
    } else {
        format!("{base}/{name}")
    }
}

fn child_title(path: &str) -> String {
    let stem = Path::new(path)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or(path);
    let title = stem.replace(['_', '.'], " ");
    let title = title.trim();
    if title.is_empty() {
        stem.trim().to_string()
    } else {
        title.to_string()
    }
}

fn is_ignored_name(name: &str) -> bool {
    name.starts_with('.') || name == "@eaDir" || name == "#recycle"
}

fn is_ignored_file_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".part") || lower.ends_with(".tmp") || lower.ends_with(".!qb")
}

fn has_video_extension(name: &str) -> bool {
    Path::new(name)
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            VIDEO_EXTENSIONS
                .iter()
                .any(|candidate| candidate.eq_ignore_ascii_case(extension))
        })
}

pub async fn persist(
    pool: &SqlitePool,
    prepared: &PreparedImport,
    json_hash: &str,
) -> Result<PersistOutcome, sqlx::Error> {
    let started_at: String = sqlx::query_scalar("SELECT strftime('%Y-%m-%dT%H:%M:%SZ', 'now')")
        .fetch_one(pool)
        .await?;

    let existing: HashMap<String, i64> =
        sqlx::query_as::<_, (String, i64)>("SELECT path, id FROM media")
            .fetch_all(pool)
            .await?
            .into_iter()
            .collect();

    let mut transaction = pool.begin().await?;
    let order = depth_order(&prepared.items);
    let mut path_to_id: HashMap<String, i64> = HashMap::new();
    let mut created = 0i64;
    let mut updated = 0i64;

    for index in order {
        let prepared_item = &prepared.items[index];
        let item = &prepared_item.item;
        let parent_id = item
            .parent_path
            .as_deref()
            .and_then(|path| path_to_id.get(path).copied());

        let media_id = if let Some(&existing_id) = existing.get(&item.path) {
            sqlx::query(
                "UPDATE media SET title = ?, description = ?, nsfw = ?, rating_url = ?, \
                 thumbnail_path = ?, banner_path = ?, duration_secs = ?, size_bytes = ?, mtime = ?, \
                 year = ?, episode_number = ?, season_number = ?, parent_id = ?, is_container = ?, \
                 available = ?, updated_at = datetime('now') WHERE id = ?",
            )
            .bind(&item.title)
            .bind(&item.description)
            .bind(i64::from(item.nsfw))
            .bind(&item.rating_url)
            .bind(&item.poster_path)
            .bind(&item.banner_path)
            .bind(item.duration_secs)
            .bind(prepared_item.size_bytes)
            .bind(prepared_item.mtime)
            .bind(item.year)
            .bind(item.episode_number)
            .bind(item.season_number)
            .bind(parent_id)
            .bind(i64::from(item.is_container))
            .bind(i64::from(prepared_item.available))
            .bind(existing_id)
            .execute(&mut *transaction)
            .await?;
            updated += 1;
            existing_id
        } else {
            let result = sqlx::query(
                "INSERT INTO media (path, title, description, nsfw, rating_url, thumbnail_path, \
                 banner_path, duration_secs, size_bytes, mtime, year, episode_number, season_number, \
                 parent_id, is_container, available, created_at, updated_at) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, \
                 COALESCE(?, CASE WHEN ? IS NOT NULL \
                 THEN strftime('%Y-%m-%dT%H:%M:%SZ', ?, 'unixepoch') \
                 ELSE strftime('%Y-%m-%dT%H:%M:%SZ', 'now') END), datetime('now'))",
            )
            .bind(&item.path)
            .bind(&item.title)
            .bind(&item.description)
            .bind(i64::from(item.nsfw))
            .bind(&item.rating_url)
            .bind(&item.poster_path)
            .bind(&item.banner_path)
            .bind(item.duration_secs)
            .bind(prepared_item.size_bytes)
            .bind(prepared_item.mtime)
            .bind(item.year)
            .bind(item.episode_number)
            .bind(item.season_number)
            .bind(parent_id)
            .bind(i64::from(item.is_container))
            .bind(i64::from(prepared_item.available))
            .bind(&item.added_at)
            .bind(prepared_item.mtime)
            .bind(prepared_item.mtime)
            .execute(&mut *transaction)
            .await?;
            created += 1;
            result.last_insert_rowid()
        };

        path_to_id.insert(item.path.clone(), media_id);
        replace_tags(&mut transaction, media_id, &item.tags).await?;
    }

    sqlx::query("DELETE FROM seasons")
        .execute(&mut *transaction)
        .await?;
    for prepared_item in &prepared.items {
        let item = &prepared_item.item;
        let (Some(parent_path), Some(season_number)) =
            (item.parent_path.as_deref(), item.season_number)
        else {
            continue;
        };
        let Some(&parent_id) = path_to_id.get(parent_path) else {
            continue;
        };
        sqlx::query("INSERT OR IGNORE INTO seasons (series_id, season_number) VALUES (?, ?)")
            .bind(parent_id)
            .bind(season_number)
            .execute(&mut *transaction)
            .await?;
    }

    let current_paths: HashSet<&str> = prepared
        .items
        .iter()
        .map(|prepared_item| prepared_item.item.path.as_str())
        .collect();
    let absent: Vec<i64> = existing
        .iter()
        .filter(|(path, _)| !current_paths.contains(path.as_str()))
        .map(|(_, id)| *id)
        .collect();
    let removed = absent.len() as i64;
    for id in absent {
        sqlx::query("DELETE FROM media WHERE id = ?")
            .bind(id)
            .execute(&mut *transaction)
            .await?;
    }

    let found = prepared.items.len() as i64;
    let expanded = prepared.expanded;
    let warnings = prepared.warnings;
    let errors = 0i64;
    let message = import_message(warnings);
    let result = sqlx::query(
        "INSERT INTO import_runs (started_at, ended_at, json_hash, found, created, updated, removed, \
         warnings, errors, expanded, status, message) \
         VALUES (?, strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), ?, ?, ?, ?, ?, ?, ?, ?, 'ok', ?)",
    )
    .bind(&started_at)
    .bind(json_hash)
    .bind(found)
    .bind(created)
    .bind(updated)
    .bind(removed)
    .bind(warnings)
    .bind(errors)
    .bind(expanded)
    .bind(&message)
    .execute(&mut *transaction)
    .await?;
    let run_id = result.last_insert_rowid();

    transaction.commit().await?;

    Ok(PersistOutcome {
        run_id,
        found,
        created,
        updated,
        removed,
        expanded,
        warnings,
        errors,
        message,
    })
}

pub async fn record_error_run(
    pool: &SqlitePool,
    json_hash: Option<&str>,
    found: i64,
    message: &str,
) -> Result<i64, sqlx::Error> {
    let result = sqlx::query(
        "INSERT INTO import_runs (started_at, ended_at, json_hash, found, errors, status, message) \
         VALUES (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), \
         strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), ?, ?, 1, 'error', ?)",
    )
    .bind(json_hash)
    .bind(found)
    .bind(message)
    .execute(pool)
    .await?;
    Ok(result.last_insert_rowid())
}

fn import_message(warnings: i64) -> Option<String> {
    if warnings == 0 {
        None
    } else {
        Some(format!("imported with {warnings} warning(s)"))
    }
}

fn depth_order(items: &[PreparedItem]) -> Vec<usize> {
    let index_by_path: HashMap<&str, usize> = items
        .iter()
        .enumerate()
        .map(|(index, prepared_item)| (prepared_item.item.path.as_str(), index))
        .collect();
    let depths: Vec<usize> = (0..items.len())
        .map(|index| {
            let mut depth = 0usize;
            let mut current = items[index].item.parent_path.as_deref();
            while let Some(parent_path) = current {
                depth += 1;
                current = index_by_path
                    .get(parent_path)
                    .and_then(|&parent_index| items[parent_index].item.parent_path.as_deref());
            }
            depth
        })
        .collect();

    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by(|&left, &right| {
        depths[left]
            .cmp(&depths[right])
            .then_with(|| items[left].item.path.cmp(&items[right].item.path))
    });
    order
}

async fn replace_tags(
    transaction: &mut Transaction<'_, Sqlite>,
    media_id: i64,
    tags: &[String],
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM media_tags WHERE media_id = ?")
        .bind(media_id)
        .execute(&mut **transaction)
        .await?;

    for name in tags {
        sqlx::query(
            "INSERT INTO tags (name) SELECT ? WHERE NOT EXISTS \
             (SELECT 1 FROM tags WHERE name = ? COLLATE NOCASE)",
        )
        .bind(name)
        .bind(name)
        .execute(&mut **transaction)
        .await?;
        let tag_id: i64 =
            sqlx::query_scalar("SELECT id FROM tags WHERE name = ? COLLATE NOCASE LIMIT 1")
                .bind(name)
                .fetch_one(&mut **transaction)
                .await?;
        sqlx::query("INSERT OR IGNORE INTO media_tags (media_id, tag_id) VALUES (?, ?)")
            .bind(media_id)
            .bind(tag_id)
            .execute(&mut **transaction)
            .await?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
