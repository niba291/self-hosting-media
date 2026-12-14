const STRONG_DELIMITERS: &[char] = &['.', '_', '(', ')', '[', ']'];
const EPISODE_SEPARATORS: &[char] = &[' ', '.', '_', '-', ':'];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Movie,
    Series,
    Anime,
    Short,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Movie => "movie",
            Kind::Series => "series",
            Kind::Anime => "anime",
            Kind::Short => "short",
        }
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

pub fn classify(directory: &str) -> (bool, bool) {
    let mut is_short = false;
    let mut is_anime = false;
    for segment in directory.split('/').filter(|segment| !segment.is_empty()) {
        let normalized = normalize_segment(segment);
        if normalized == "shorts" {
            is_short = true;
        }
        if normalized == "anime" {
            is_anime = true;
        }
    }
    (is_short, is_anime)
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

const CLASSIFICATION_SEGMENTS: &[&str] = &["shorts", "anime"];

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
    find_season_episode(&characters)
        .or_else(|| find_numeric_episode(&characters))
        .or_else(|| find_marker_episode(&characters, &['e', 'p']))
        .or_else(|| find_marker_episode(&characters, &['e']))
        .or_else(|| leading_number(&characters))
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

fn find_season_episode(characters: &[char]) -> Option<i64> {
    let mut index = 0;
    while index < characters.len() {
        let boundary = index == 0 || !characters[index - 1].is_ascii_alphanumeric();
        if characters[index] == 's' && boundary {
            let mut cursor = index + 1;
            let season_start = cursor;
            while cursor < characters.len() && characters[cursor].is_ascii_digit() {
                cursor += 1;
            }
            if cursor > season_start && cursor < characters.len() && characters[cursor] == 'e' {
                let mut episode_cursor = cursor + 1;
                let episode_start = episode_cursor;
                while episode_cursor < characters.len()
                    && characters[episode_cursor].is_ascii_digit()
                {
                    episode_cursor += 1;
                }
                if episode_cursor > episode_start {
                    return digits_to_number(&characters[episode_start..episode_cursor]);
                }
            }
        }
        index += 1;
    }
    None
}

fn find_numeric_episode(characters: &[char]) -> Option<i64> {
    let mut index = 1;
    while index + 1 < characters.len() {
        if characters[index] == 'x'
            && characters[index - 1].is_ascii_digit()
            && characters[index + 1].is_ascii_digit()
        {
            let mut cursor = index + 1;
            while cursor < characters.len() && characters[cursor].is_ascii_digit() {
                cursor += 1;
            }
            return digits_to_number(&characters[index + 1..cursor]);
        }
        index += 1;
    }
    None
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
    fn classifies_shorts_and_anime_segments() {
        assert_eq!(classify("shorts"), (true, false));
        assert_eq!(classify("Clips/Shorts/Funny"), (true, false));
        assert_eq!(classify("Anime/Show"), (false, true));
        assert_eq!(classify("animé/Show"), (false, true));
        assert_eq!(classify("Series/Show"), (false, false));
        assert_eq!(classify(""), (false, false));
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
    fn parses_episode_patterns() {
        assert_eq!(episode_number("Show.S01E02"), Some(2));
        assert_eq!(episode_number("Show.1x04"), Some(4));
        assert_eq!(episode_number("Show.EP03"), Some(3));
        assert_eq!(episode_number("Show.E05"), Some(5));
        assert_eq!(episode_number("07 - Pilot"), Some(7));
        assert_eq!(episode_number("Pilot"), None);
        assert_eq!(episode_number("Some Show"), None);
    }
}
