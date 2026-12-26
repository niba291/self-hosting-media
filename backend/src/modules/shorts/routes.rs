use std::collections::HashMap;

use axum::Json;
use axum::extract::{Query, State};
use sqlx::{QueryBuilder, SqlitePool};

use crate::core::error::AppError;
use crate::state::AppState;

use super::models::ShortsResponse;
use crate::modules::media::shared::{
    MEDIA_COLUMNS, MEDIA_FROM, MediaRow, apply_exclude_container_ids, bad_request,
    expand_excluded_container_ids, load_tags_for, parse_excluded_container_ids,
};

const DEFAULT_PAGE: i64 = 1;
const DEFAULT_PAGE_SIZE: i64 = 10;
const MAX_PAGE_SIZE: i64 = 30;

pub async fn list_shorts(
    State(state): State<AppState>,
    Query(params): Query<Vec<(String, String)>>,
) -> Result<Json<ShortsResponse>, AppError> {
    let query = parse_query(&params)?;
    let pool = state.pool();
    let excluded = expand_excluded_container_ids(pool, &query.exclude_container_ids).await?;

    let mut count = QueryBuilder::new(
        "SELECT COUNT(*) FROM media WHERE media.is_container = 0 AND media.available = 1 AND media.duration_secs IS NOT NULL AND media.duration_secs < 480",
    );
    apply_exclude_container_ids(&mut count, &excluded);
    let total: i64 = count.build_query_scalar().fetch_one(pool).await?;

    let offset = (query.page - 1).saturating_mul(query.page_size);

    let page_rows: Vec<MediaRow> = if let Some(seed) = &query.seed {
        let mut ids_builder = QueryBuilder::new(
            "SELECT media.id FROM media WHERE media.is_container = 0 AND media.available = 1 AND media.duration_secs IS NOT NULL AND media.duration_secs < 480",
        );
        apply_exclude_container_ids(&mut ids_builder, &excluded);
        let mut ids: Vec<i64> = ids_builder.build_query_scalar().fetch_all(pool).await?;
        let seed_hash = seed_hash(seed);
        ids.sort_unstable_by(|left, right| {
            seeded_key(seed_hash, *left)
                .cmp(&seeded_key(seed_hash, *right))
                .then_with(|| left.cmp(right))
        });
        let start = usize::try_from(offset).unwrap_or(usize::MAX);
        let page_ids: Vec<i64> = ids
            .into_iter()
            .skip(start)
            .take(usize::try_from(query.page_size).unwrap_or(0))
            .collect();
        fetch_rows_by_ids(pool, &page_ids).await?
    } else {
        let mut builder = QueryBuilder::new(format!(
            "SELECT {}{} WHERE media.is_container = 0 AND media.available = 1 AND media.duration_secs IS NOT NULL AND media.duration_secs < 480",
            MEDIA_COLUMNS, MEDIA_FROM
        ));
        apply_exclude_container_ids(&mut builder, &excluded);
        builder.push(" ORDER BY media.created_at DESC, media.id DESC");
        builder.push(" LIMIT ").push_bind(query.page_size);
        builder.push(" OFFSET ").push_bind(offset);
        builder.build_query_as().fetch_all(pool).await?
    };

    let ids: Vec<i64> = page_rows.iter().map(|row| row.id).collect();
    let mut tags = load_tags_for(pool, &ids).await?;
    let items = page_rows
        .into_iter()
        .map(|row| {
            let media_tags = tags.remove(&row.id).unwrap_or_default();
            row.to_summary(media_tags, None)
        })
        .collect::<Vec<_>>();

    let has_more = offset.saturating_add(items.len() as i64) < total;

    Ok(Json(ShortsResponse {
        items,
        total,
        page: query.page,
        page_size: query.page_size,
        has_more,
    }))
}

async fn fetch_rows_by_ids(pool: &SqlitePool, ids: &[i64]) -> Result<Vec<MediaRow>, sqlx::Error> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let mut builder = QueryBuilder::new(format!(
        "SELECT {MEDIA_COLUMNS}{MEDIA_FROM} WHERE media.id IN ("
    ));
    {
        let mut separated = builder.separated(", ");
        for id in ids {
            separated.push_bind(*id);
        }
    }
    builder.push(")");
    let rows: Vec<MediaRow> = builder.build_query_as().fetch_all(pool).await?;
    let mut by_id: HashMap<i64, MediaRow> = rows.into_iter().map(|row| (row.id, row)).collect();
    Ok(ids.iter().filter_map(|id| by_id.remove(id)).collect())
}

#[derive(Debug)]
struct ShortsQuery {
    page: i64,
    page_size: i64,
    seed: Option<String>,
    exclude_container_ids: Vec<i64>,
}

fn parse_query(params: &[(String, String)]) -> Result<ShortsQuery, AppError> {
    let mut query = ShortsQuery {
        page: DEFAULT_PAGE,
        page_size: DEFAULT_PAGE_SIZE,
        seed: None,
        exclude_container_ids: parse_excluded_container_ids(params)?,
    };

    for (key, value) in params {
        match key.as_str() {
            "page" => {
                let page = parse_i64("page", value)?;
                if page < 1 {
                    return Err(bad_request("page must be at least 1"));
                }
                query.page = page;
            }
            "pageSize" => {
                let page_size = parse_i64("pageSize", value)?;
                if !(1..=MAX_PAGE_SIZE).contains(&page_size) {
                    return Err(bad_request(format!(
                        "pageSize must be between 1 and {MAX_PAGE_SIZE}"
                    )));
                }
                query.page_size = page_size;
            }
            "seed" => {
                let trimmed = value.trim();
                query.seed = if trimmed.is_empty() {
                    None
                } else {
                    Some(trimmed.to_string())
                };
            }
            _ => {}
        }
    }

    Ok(query)
}

fn parse_i64(name: &str, value: &str) -> Result<i64, AppError> {
    value
        .trim()
        .parse::<i64>()
        .map_err(|_| bad_request(format!("invalid number for {name}: {value:?}")))
}

fn seed_hash(seed: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in seed.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn seeded_key(seed_hash: u64, id: i64) -> u64 {
    let mut mixed = seed_hash ^ (id as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    mixed ^= mixed >> 30;
    mixed = mixed.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    mixed ^= mixed >> 27;
    mixed = mixed.wrapping_mul(0x94d0_49bb_1331_11eb);
    mixed ^= mixed >> 31;
    mixed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_hash_is_deterministic() {
        assert_eq!(seed_hash("alpha"), seed_hash("alpha"));
        assert_ne!(seed_hash("alpha"), seed_hash("beta"));
        assert_ne!(seed_hash("alpha"), seed_hash("alpha-2"));
    }

    #[test]
    fn seeded_key_is_stable_for_same_seed_and_id() {
        let hash = seed_hash("feed-42");
        assert_eq!(seeded_key(hash, 7), seeded_key(hash, 7));
        assert_ne!(seeded_key(hash, 7), seeded_key(hash, 8));
        assert_ne!(
            seeded_key(seed_hash("one"), 7),
            seeded_key(seed_hash("two"), 7)
        );
    }

    #[test]
    fn seeded_order_covers_all_ids_without_duplicates() {
        let hash = seed_hash("cover");
        let mut keys: Vec<u64> = (1..=20).map(|id| seeded_key(hash, id)).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), 20);
    }
}
