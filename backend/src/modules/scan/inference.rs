const STRONG_DELIMITERS: &[char] = &['.', '_', '(', ')', '[', ']'];
const EPISODE_SEPARATORS: &[char] = &[' ', '.', '_', '-', ':'];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Movie,
    Series,
    Short,
    Video,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Movie => "movie",
            Kind::Series => "series",
            Kind::Short => "short",
            Kind::Video => "video",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderCategory {
    Series,
    Peliculas,
    Videos,
    Shorts,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DirectFolder {
    Loose,
    OneLevel(String),
    Collection { path: String, key: String },
}

/// Locate the category segment of a directory path. Returns the category and
/// the index (in the full segment list) of the first segment below it — the
/// show/movie folder for series/peliculas, or `segments.len()` when the file
/// sits directly inside the category folder.
pub fn folder_category(directory: &str) -> Option<(FolderCategory, usize)> {
    let segments: Vec<&str> = directory
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect();
    let start = match segments.first() {
        Some(first) if normalize_segment(first) == "folders" => 1,
        _ => 0,
    };
    let category_segment = segments.get(start)?;
    let category = match normalize_segment(category_segment).as_str() {
        "series" | "anime" => FolderCategory::Series,
        "peliculas" | "pelicula" | "movies" | "movie" => FolderCategory::Peliculas,
        "videos" | "video" => FolderCategory::Videos,
        "shorts" | "short" => FolderCategory::Shorts,
        _ => return None,
    };
    Some((category, start + 1))
}

pub fn direct_folders_layout(directory: &str) -> Option<DirectFolder> {
    let segments: Vec<&str> = directory
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect();
    if segments
        .first()
        .is_none_or(|first| normalize_segment(first) != "folders")
    {
        return None;
    }
    let rest = &segments[1..];
    match rest.len() {
        0 => Some(DirectFolder::Loose),
        1 => Some(DirectFolder::OneLevel(format!("folders/{}", rest[0]))),
        _ => Some(DirectFolder::Collection {
            path: format!("folders/{}/{}", rest[0], rest[1]),
            key: normalize_segment(rest[1]),
        }),
    }
}

#[derive(Debug)]
struct Token {
    text: String,
    before: Option<char>,
    after: Option<char>,
}

pub fn normalize_segment(segment: &str) -> String {
    segment
        .chars()
        .flat_map(char::to_lowercase)
        .map(|character| match character {
            'á' | 'à' | 'ä' | 'â' | 'ã' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            other => other,
        })
        .collect()
}

pub fn is_short_path(directory: &str) -> bool {
    directory
        .split('/')
        .filter(|segment| !segment.is_empty())
        .any(|segment| {
            let normalized = normalize_segment(segment);
            normalized == "shorts" || normalized == "short"
        })
}

pub const SHORT_MAX_DURATION_SECS: f64 = 480.0;

pub fn standalone_kind(duration_secs: Option<f64>) -> Kind {
    match duration_secs {
        Some(duration) if duration <= SHORT_MAX_DURATION_SECS => Kind::Short,
        _ => Kind::Movie,
    }
}

const GENERIC_ROOT_SEGMENTS: &[&str] = &[
    "folders",
    "folder",
    "shorts",
    "media",
    "videos",
    "video",
    "peliculas",
    "movies",
    "series",
    "anime",
    "downloads",
    "download",
    "descargas",
];

const CLASSIFICATION_SEGMENTS: &[&str] = &[
    "shorts",
    "short",
    "anime",
    "series",
    "peliculas",
    "pelicula",
    "movies",
    "movie",
    "videos",
    "video",
];

pub fn path_tags(directory: &str) -> Vec<String> {
    let mut tags: Vec<String> = Vec::new();
    for (index, segment) in directory
        .split('/')
        .filter(|segment| !segment.is_empty())
        .enumerate()
    {
        let normalized = normalize_segment(segment);
        if index == 0 && GENERIC_ROOT_SEGMENTS.contains(&normalized.as_str()) {
            continue;
        }
        if CLASSIFICATION_SEGMENTS.contains(&normalized.as_str()) {
            continue;
        }
        if let Some(tag) = camel_tag(&normalized)
            && !tags.contains(&tag)
        {
            tags.push(tag);
        }
    }
    tags
}

fn camel_tag(segment: &str) -> Option<String> {
    let mut parts = segment
        .split(|character| {
            character == '_' || character == '-' || character == ' ' || character == '.'
        })
        .filter(|part| !part.is_empty());
    let first = parts.next()?;
    let mut tag = first.to_string();
    for part in parts {
        let mut chars = part.chars();
        if let Some(head) = chars.next() {
            tag.extend(head.to_uppercase());
            tag.push_str(chars.as_str());
        }
    }
    if tag.is_empty() { None } else { Some(tag) }
}

pub fn clean_title(name: &str) -> String {
    collapse_whitespace(&name.replace(['_', '.'], " "))
}

pub fn title_and_year(name: &str) -> (String, Option<i64>) {
    let cleaned = clean_title(name);
    let tokens = tokenize(name);
    match find_year_token(&tokens) {
        Some((index, year)) => {
            let words: Vec<&str> = tokens
                .iter()
                .enumerate()
                .filter(|(position, _)| *position != index)
                .map(|(_, token)| token.text.as_str())
                .collect();
            let title = collapse_whitespace(&words.join(" "));
            let title = if title.is_empty() { cleaned } else { title };
            (title, Some(year))
        }
        None => (cleaned, None),
    }
}

pub fn detect_year(name: &str) -> Option<i64> {
    find_year_token(&tokenize(name)).map(|(_, year)| year)
}

pub fn episode_number(name: &str) -> Option<i64> {
    let characters: Vec<char> = name.to_lowercase().chars().collect();
    find_season_episode_pair(&characters)
        .map(|(_, episode)| episode)
        .or_else(|| find_numeric_episode(&characters))
        .or_else(|| find_marker_episode(&characters, &['e', 'p']))
        .or_else(|| find_marker_episode(&characters, &['e']))
        .or_else(|| find_marker_episode(&characters, &['c', 'a', 'p', 'i', 't', 'u', 'l', 'o']))
        .or_else(|| find_marker_episode(&characters, &['c', 'a', 'p', 'í', 't', 'u', 'l', 'o']))
        .or_else(|| find_marker_episode(&characters, &['c', 'a', 'p']))
        .or_else(|| leading_number(&characters))
}

pub fn has_episode_marker(name: &str) -> bool {
    let characters: Vec<char> = name.to_lowercase().chars().collect();
    find_season_episode_pair(&characters).is_some()
        || find_marker_episode(&characters, &['e', 'p']).is_some()
        || find_marker_episode(&characters, &['e']).is_some()
        || find_marker_episode(&characters, &['c', 'a', 'p', 'i', 't', 'u', 'l', 'o']).is_some()
        || find_marker_episode(&characters, &['c', 'a', 'p', 'í', 't', 'u', 'l', 'o']).is_some()
        || find_marker_episode(&characters, &['c', 'a', 'p']).is_some()
}

/// Season encoded in a filename (`S02E03`, `2x03`), if any.
pub fn season_number(name: &str) -> Option<i64> {
    let characters: Vec<char> = name.to_lowercase().chars().collect();
    find_season_episode_pair(&characters).map(|(season, _)| season)
}

/// Title for an episode file: the usual `title_and_year` cleanup without the
/// episode marker (`S01E02`, `1x04`, `E05`) or the leading episode number, so
/// rows read "Pilot" instead of "Show S01E02". Falls back to the plain title.
pub fn episode_title(name: &str) -> String {
    let tokens = tokenize(name);
    let episode = episode_number(name);
    let kept: Vec<&str> = tokens
        .iter()
        .enumerate()
        .filter(|(index, token)| {
            if !token
                .text
                .chars()
                .any(|character| character.is_alphanumeric())
            {
                return false;
            }
            let lower = token.text.to_lowercase();
            if is_episode_marker_token(&lower) {
                return false;
            }
            // Leading bare number is the episode number ("01 - Pilot").
            if *index == 0
                && tokens.len() > 1
                && Some(lower.clone()) == tokens.first().map(|first| first.text.to_lowercase())
                && lower.chars().all(|character| character.is_ascii_digit())
                && episode.is_some_and(|number| lower.parse::<i64>().ok() == Some(number))
            {
                return false;
            }
            true
        })
        .map(|(_, token)| token.text.as_str())
        .collect();
    if kept.is_empty() {
        return title_and_year(name).0;
    }
    title_and_year(&kept.join(" ")).0
}

fn is_episode_marker_token(lower: &str) -> bool {
    if season_episode_pair_of(lower).is_some() {
        return true;
    }
    for marker in ["ep", "e", "s"] {
        if let Some(rest) = lower.strip_prefix(marker)
            && !rest.is_empty()
            && rest.chars().all(|character| character.is_ascii_digit())
        {
            return true;
        }
    }
    false
}

fn season_episode_pair_of(lower: &str) -> Option<(i64, i64)> {
    let characters: Vec<char> = lower.chars().collect();
    find_season_episode_pair(&characters)
}

const SPECIAL_SEGMENTS: &[&str] = &[
    "specials",
    "special",
    "especiales",
    "extras",
    "extra",
    "ovas",
    "ova",
];

/// Season encoded by a directory segment: `Season 2`, `Temporada 2`,
/// `Season02`, `S02`, `Temp 2` -> that number; `Specials`/`Extras` -> 0.
pub fn season_from_segment(segment: &str) -> Option<i64> {
    let normalized = normalize_segment(segment.trim());
    if SPECIAL_SEGMENTS.contains(&normalized.as_str()) {
        return Some(0);
    }
    for prefix in ["seasson", "season", "temporada", "temp", "s"] {
        let Some(rest) = normalized.strip_prefix(prefix) else {
            continue;
        };
        // Require a boundary after the prefix so "show" is not read as S + "how".
        if !rest.is_empty() {
            let first = rest.chars().next().unwrap();
            if !(first.is_ascii_digit() || matches!(first, ' ' | '_' | '-' | '.')) {
                continue;
            }
        }
        let digits: String = rest
            .trim_start_matches([' ', '_', '-', '.'])
            .chars()
            .take_while(|character| character.is_ascii_digit())
            .collect();
        if digits.is_empty() {
            continue;
        }
        if let Ok(number) = digits.parse::<i64>() {
            return Some(number);
        }
    }
    None
}

/// First segment of a directory path that encodes a season, with its index.
pub fn season_in_path(directory: &str) -> Option<(usize, i64)> {
    directory
        .split('/')
        .filter(|segment| !segment.is_empty())
        .enumerate()
        .find_map(|(index, segment)| season_from_segment(segment).map(|season| (index, season)))
}

pub fn is_generic_segment(segment: &str) -> bool {
    GENERIC_ROOT_SEGMENTS.contains(&normalize_segment(segment).as_str())
}

/// Decide whether a non-short file belongs to a series/anime rooted at a
/// directory, and which season the path encodes. Returns (root, season):
///
/// 1. A season segment (`Show/Season 2/...`) roots the series at the segment
///    before the season folder.
/// 2. Under a `series/`/`anime/` library segment, the next segment is the show
///    (`Series/Show/anything/...`), whatever sits below it.
/// 3. A strong filename marker (`Show.S02E03`, `2x03`) in a named directory
///    roots the series at that directory — a single-episode series still
///    becomes a container.
pub fn series_root(directory: &str, file_stem: &str) -> Option<(String, Option<i64>)> {
    let segments: Vec<&str> = directory
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect();
    if segments.is_empty() {
        return None;
    }

    if let Some((index, season)) = season_in_path(directory)
        && index > 0
    {
        let root = segments[..index].join("/");
        if !root.is_empty() && !is_generic_segment(segments[index - 1]) {
            return Some((root, Some(season)));
        }
        return None;
    }

    for (index, segment) in segments.iter().enumerate() {
        let normalized = normalize_segment(segment);
        if (normalized == "series" || normalized == "anime") && index + 1 < segments.len() {
            let root = segments[..=index + 1].join("/");
            let season = season_in_path(directory)
                .filter(|(season_index, _)| *season_index > index + 1)
                .map(|(_, season)| season)
                .or_else(|| season_number(file_stem));
            return Some((root, season));
        }
    }

    if has_episode_marker(file_stem) && !is_generic_segment(segments[segments.len() - 1]) {
        return Some((directory.to_string(), season_number(file_stem)));
    }

    None
}

fn collapse_whitespace(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn is_delimiter(character: char) -> bool {
    character.is_whitespace() || STRONG_DELIMITERS.contains(&character)
}

fn tokenize(name: &str) -> Vec<Token> {
    let characters: Vec<char> = name.chars().collect();
    let mut tokens = Vec::new();
    let mut index = 0;
    let mut before: Option<char> = None;

    while index < characters.len() {
        if is_delimiter(characters[index]) {
            before = Some(characters[index]);
            index += 1;
            continue;
        }

        let start = index;
        while index < characters.len() && !is_delimiter(characters[index]) {
            index += 1;
        }
        let text: String = characters[start..index].iter().collect();
        tokens.push(Token {
            text,
            before,
            after: characters.get(index).copied(),
        });
    }

    tokens
}

fn find_year_token(tokens: &[Token]) -> Option<(usize, i64)> {
    for (index, token) in tokens.iter().enumerate() {
        if token.text.len() != 4
            || !token
                .text
                .chars()
                .all(|character| character.is_ascii_digit())
        {
            continue;
        }
        let Ok(year) = token.text.parse::<i64>() else {
            continue;
        };
        if !(1900..=2099).contains(&year) {
            continue;
        }
        let strong_before = token
            .before
            .is_some_and(|character| STRONG_DELIMITERS.contains(&character));
        let strong_after = token
            .after
            .is_some_and(|character| STRONG_DELIMITERS.contains(&character));
        if tokens.len() == 1 || strong_before || strong_after {
            return Some((index, year));
        }
    }
    None
}

fn find_season_episode_pair(characters: &[char]) -> Option<(i64, i64)> {
    let mut index = 0;
    while index < characters.len() {
        let boundary = index == 0 || !characters[index - 1].is_ascii_alphanumeric();
        if characters[index] == 's' && boundary {
            let mut cursor = index + 1;
            let season_start = cursor;
            while cursor < characters.len() && characters[cursor].is_ascii_digit() {
                cursor += 1;
            }
            // `S02` alone is a season marker, not a season+episode pair.
            if cursor > season_start && cursor < characters.len() && characters[cursor] == 'e' {
                let mut episode_cursor = cursor + 1;
                let episode_start = episode_cursor;
                while episode_cursor < characters.len()
                    && characters[episode_cursor].is_ascii_digit()
                {
                    episode_cursor += 1;
                }
                if episode_cursor > episode_start {
                    let season = digits_to_number(&characters[season_start..cursor])?;
                    let episode = digits_to_number(&characters[episode_start..episode_cursor])?;
                    return Some((season, episode));
                }
            }
        }
        index += 1;
    }
    find_numeric_season_episode_pair(characters)
}

fn find_numeric_season_episode_pair(characters: &[char]) -> Option<(i64, i64)> {
    let mut index = 1;
    while index + 1 < characters.len() {
        if characters[index] == 'x'
            && characters[index - 1].is_ascii_digit()
            && characters[index + 1].is_ascii_digit()
        {
            let mut season_start = index - 1;
            while season_start > 0 && characters[season_start - 1].is_ascii_digit() {
                season_start -= 1;
            }
            let mut cursor = index + 1;
            while cursor < characters.len() && characters[cursor].is_ascii_digit() {
                cursor += 1;
            }
            let season = digits_to_number(&characters[season_start..index])?;
            let episode = digits_to_number(&characters[index + 1..cursor])?;
            if season <= 99 && episode <= 999 {
                return Some((season, episode));
            }
        }
        index += 1;
    }
    None
}

fn find_numeric_episode(characters: &[char]) -> Option<i64> {
    find_numeric_season_episode_pair(characters).map(|(_, episode)| episode)
}

fn find_marker_episode(characters: &[char], marker: &[char]) -> Option<i64> {
    let mut index = 0;
    while index + marker.len() <= characters.len() {
        let boundary = index == 0 || !characters[index - 1].is_ascii_alphanumeric();
        if &characters[index..index + marker.len()] == marker && boundary {
            let mut cursor = index + marker.len();
            let mut skipped = 0;
            while cursor < characters.len()
                && EPISODE_SEPARATORS.contains(&characters[cursor])
                && skipped < 2
            {
                cursor += 1;
                skipped += 1;
            }
            let start = cursor;
            while cursor < characters.len() && characters[cursor].is_ascii_digit() {
                cursor += 1;
            }
            if cursor > start {
                return digits_to_number(&characters[start..cursor]);
            }
        }
        index += 1;
    }
    None
}

fn leading_number(characters: &[char]) -> Option<i64> {
    let mut cursor = 0;
    while cursor < characters.len() && characters[cursor].is_ascii_digit() {
        cursor += 1;
    }
    if cursor == 0 {
        None
    } else {
        digits_to_number(&characters[..cursor])
    }
}

fn digits_to_number(characters: &[char]) -> Option<i64> {
    characters.iter().collect::<String>().parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_short_paths() {
        assert!(is_short_path("shorts"));
        assert!(is_short_path("Clips/Shorts/Funny"));
        assert!(!is_short_path("Anime/Show"));
        assert!(!is_short_path("Series/Show"));
        assert!(!is_short_path(""));
    }

    #[test]
    fn normalizes_accents_and_case() {
        assert_eq!(normalize_segment("Animé"), "anime");
        assert_eq!(normalize_segment("SHORTS"), "shorts");
        assert_eq!(normalize_segment("Ñandú"), "nandu");
    }

    #[test]
    fn extracts_years_only_from_strong_separators() {
        assert_eq!(
            title_and_year("The.Matrix.1999.1080p.BluRay"),
            ("The Matrix 1080p BluRay".to_string(), Some(1999))
        );
        assert_eq!(
            title_and_year("Movie (2020)"),
            ("Movie".to_string(), Some(2020))
        );
        assert_eq!(
            title_and_year("Blade Runner 2049"),
            ("Blade Runner 2049".to_string(), None)
        );
        assert_eq!(title_and_year("1917"), ("1917".to_string(), Some(1917)));
        assert_eq!(title_and_year("Some_Show"), ("Some Show".to_string(), None));
    }

    #[test]
    fn detects_year_for_directories() {
        assert_eq!(detect_year("Show.2021.1080p"), Some(2021));
        assert_eq!(detect_year("Show"), None);
    }

    #[test]
    fn standalone_kind_uses_eight_minute_threshold() {
        assert_eq!(standalone_kind(Some(479.9)), Kind::Short);
        assert_eq!(standalone_kind(Some(480.0)), Kind::Short);
        assert_eq!(standalone_kind(Some(480.1)), Kind::Movie);
        assert_eq!(standalone_kind(Some(3600.0)), Kind::Movie);
        assert_eq!(standalone_kind(None), Kind::Movie);
    }

    #[test]
    fn path_tags_come_from_folder_segments() {
        assert_eq!(
            path_tags("folders/genshin_impact/furina"),
            vec!["genshinImpact", "furina"]
        );
        assert_eq!(
            path_tags("folders/overwatch/kiriko/asrm"),
            vec!["overwatch", "kiriko", "asrm"]
        );
        assert_eq!(path_tags("shorts"), Vec::<String>::new());
        assert_eq!(path_tags(""), Vec::<String>::new());
        assert_eq!(path_tags("peliculas"), Vec::<String>::new());
    }

    #[test]
    fn parses_season_segments() {
        assert_eq!(season_from_segment("Season 1"), Some(1));
        assert_eq!(season_from_segment("Season 02"), Some(2));
        assert_eq!(season_from_segment("seasson_1"), Some(1));
        assert_eq!(season_from_segment("Seasson 3"), Some(3));
        assert_eq!(season_from_segment("Temporada 3"), Some(3));
        assert_eq!(season_from_segment("temporada01"), Some(1));
        assert_eq!(season_from_segment("S02"), Some(2));
        assert_eq!(season_from_segment("Specials"), Some(0));
        assert_eq!(season_from_segment("Especiales"), Some(0));
        assert_eq!(season_from_segment("Show"), None);
        assert_eq!(season_from_segment("2019"), None);
        assert_eq!(season_in_path("Series/Show/Season 2/extra"), Some((2, 2)));
    }

    #[test]
    fn parses_season_episode_pairs() {
        assert_eq!(season_number("Show.S02E03"), Some(2));
        assert_eq!(season_number("Show.2x03"), Some(2));
        assert_eq!(season_number("Show.E03"), None);
        assert_eq!(season_number("Pilot"), None);
    }

    #[test]
    fn finds_series_roots() {
        assert_eq!(
            series_root("Series/Show/Season 2", "Show.S02E01"),
            Some(("Series/Show".to_string(), Some(2)))
        );
        assert_eq!(
            series_root("Series/Show", "Show.S01E01"),
            Some(("Series/Show".to_string(), Some(1)))
        );
        assert_eq!(
            series_root("anime/Frieren/Subfolder", "01 - Pilot"),
            Some(("anime/Frieren".to_string(), None))
        );
        assert_eq!(
            series_root("folders/neo_genesis_evangelio/seasson_1", "cap_1"),
            Some(("folders/neo_genesis_evangelio".to_string(), Some(1)))
        );
        assert_eq!(
            series_root("folders/neo_genesis_evangelio", "cap_1"),
            Some(("folders/neo_genesis_evangelio".to_string(), None))
        );
        assert_eq!(
            series_root("MyShow", "MyShow.S03E01"),
            Some(("MyShow".to_string(), Some(3)))
        );
        assert_eq!(series_root("Movies", "Dune.2021"), None);
        assert_eq!(series_root("Movies/Dune", "Dune.2021"), None);
        assert_eq!(series_root("", "Show.S01E01"), None);
        assert_eq!(series_root("Series/Season 1", "ep.mkv"), None);
        assert_eq!(
            series_root("Series/Show", "pilot"),
            Some(("Series/Show".to_string(), None))
        );
    }

    #[test]
    fn cleans_episode_titles() {
        assert_eq!(episode_title("Show.S01E02"), "Show");
        assert_eq!(episode_title("01 - Pilot"), "Pilot");
        assert_eq!(episode_title("Show.E05.The.End"), "Show The End");
        assert_eq!(episode_title("Pilot"), "Pilot");
    }

    #[test]
    fn finds_folder_categories() {
        use super::FolderCategory::*;
        assert_eq!(
            folder_category("folders/series/Show/Season 1"),
            Some((Series, 2))
        );
        assert_eq!(folder_category("folders/anime/Show"), Some((Series, 2)));
        assert_eq!(
            folder_category("folders/peliculas/Dune"),
            Some((Peliculas, 2))
        );
        assert_eq!(folder_category("folders/videos"), Some((Videos, 2)));
        assert_eq!(folder_category("folders/shorts"), Some((Shorts, 2)));
        assert_eq!(folder_category("Series/Show"), Some((Series, 1)));
        assert_eq!(folder_category("peliculas"), Some((Peliculas, 1)));
        assert_eq!(folder_category("folders/genshin/furina"), None);
        assert_eq!(folder_category(""), None);
        assert_eq!(folder_category("folders"), None);
        assert_eq!(
            direct_folders_layout("folders/residentEvil0"),
            Some(DirectFolder::OneLevel("folders/residentEvil0".to_string()))
        );
        assert_eq!(
            direct_folders_layout("folders/overwatch/kiriko/asmr"),
            Some(DirectFolder::Collection {
                path: "folders/overwatch/kiriko".to_string(),
                key: "kiriko".to_string(),
            })
        );
        assert_eq!(direct_folders_layout("folders"), Some(DirectFolder::Loose));
    }

    #[test]
    fn parses_episode_patterns() {
        assert_eq!(episode_number("Show.S01E02"), Some(2));
        assert_eq!(episode_number("Show.1x04"), Some(4));
        assert_eq!(episode_number("Show.EP03"), Some(3));
        assert_eq!(episode_number("Show.E05"), Some(5));
        assert_eq!(episode_number("cap_1"), Some(1));
        assert_eq!(episode_number("cap2"), Some(2));
        assert_eq!(episode_number("capitulo_3"), Some(3));
        assert_eq!(episode_number("capítulo 4"), Some(4));
        assert_eq!(episode_number("07 - Pilot"), Some(7));
        assert_eq!(episode_number("Pilot"), None);
        assert_eq!(episode_number("Some Show"), None);
        assert_eq!(
            episode_number("[savetwt.com] couchpanda - 2057033736072339690 - 854x480"),
            None
        );
        assert_eq!(
            season_number("[savetwt.com] couchpanda - 2057033736072339690 - 854x480"),
            None
        );
        assert!(!has_episode_marker(
            "[savetwt.com] couchpanda - 2057033736072339690 - 854x480"
        ));
    }
}
