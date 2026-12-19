use super::filters::{SortField, SortOrder};
use super::parse;
use super::sql::escape_like;

#[test]
fn escapes_like_wildcards() {
    assert_eq!(escape_like("100%_a\\b"), "100\\%\\_a\\\\b");
}

#[test]
fn parses_defaults_from_empty_query() {
    let filters = parse(Vec::new()).expect("empty query should parse");
    assert_eq!(filters.page, 1);
    assert_eq!(filters.page_size, 40);
    assert!(filters.include_containers);
    assert_eq!(filters.sort, SortField::Added);
    assert_eq!(filters.order, SortOrder::Desc);
}

#[test]
fn deduplicates_repeated_tags() {
    let filters = parse(vec![
        ("tag".to_string(), "drama".to_string()),
        ("tag".to_string(), " drama ".to_string()),
    ])
    .expect("query should parse");
    assert_eq!(filters.tags, vec!["drama"]);
}

#[test]
fn parses_and_deduplicates_excluded_container_ids() {
    let filters = parse(vec![
        ("excludeContainerIds".to_string(), " 5 ".to_string()),
        ("excludeContainerIds".to_string(), "5".to_string()),
        ("excludeContainerIds".to_string(), "7".to_string()),
    ])
    .expect("query should parse");
    assert_eq!(filters.exclude_container_ids, vec![5, 7]);
    assert!(parse(vec![("excludeContainerIds".to_string(), "0".to_string())]).is_err());
    assert!(parse(vec![("excludeContainerIds".to_string(), "abc".to_string())]).is_err());
}
