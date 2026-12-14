#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ByteRange {
    pub start: u64,
    pub end: u64,
}

impl ByteRange {
    pub fn len(&self) -> u64 {
        self.end - self.start + 1
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RangeSelection {
    Full,
    Partial(ByteRange),
    Unsatisfiable,
}

pub(super) fn parse(header: Option<&str>, size: u64) -> RangeSelection {
    let Some(header) = header else {
        return RangeSelection::Full;
    };
    let Some((unit, spec)) = header.split_once('=') else {
        return RangeSelection::Full;
    };
    if !unit.trim().eq_ignore_ascii_case("bytes") {
        return RangeSelection::Full;
    }

    let spec = spec.trim();
    if spec.is_empty() || spec.contains(',') {
        return RangeSelection::Full;
    }

    let Some((start, end)) = spec.split_once('-') else {
        return RangeSelection::Full;
    };
    let start = start.trim();
    let end = end.trim();

    if start.is_empty() {
        let Ok(suffix) = end.parse::<u64>() else {
            return RangeSelection::Full;
        };
        if suffix == 0 || size == 0 {
            return RangeSelection::Unsatisfiable;
        }

        return RangeSelection::Partial(ByteRange {
            start: size.saturating_sub(suffix),
            end: size - 1,
        });
    }

    let Ok(start) = start.parse::<u64>() else {
        return RangeSelection::Full;
    };

    let end = if end.is_empty() {
        if size == 0 {
            return RangeSelection::Unsatisfiable;
        }
        size - 1
    } else {
        let Ok(end) = end.parse::<u64>() else {
            return RangeSelection::Full;
        };
        if end < start {
            return RangeSelection::Full;
        }
        end.min(size.saturating_sub(1))
    };

    if start >= size {
        return RangeSelection::Unsatisfiable;
    }

    RangeSelection::Partial(ByteRange { start, end })
}

#[cfg(test)]
mod tests {
    use super::{ByteRange, RangeSelection, parse};

    #[test]
    fn accepts_uppercase_unit_and_spaces() {
        let selection = parse(Some("bytes = 0-4"), 100);

        assert_eq!(
            selection,
            RangeSelection::Partial(ByteRange { start: 0, end: 4 })
        );
    }

    #[test]
    fn open_ended_range_runs_to_the_end() {
        let selection = parse(Some("bytes=90-"), 100);

        assert_eq!(
            selection,
            RangeSelection::Partial(ByteRange { start: 90, end: 99 })
        );
    }

    #[test]
    fn single_byte_range() {
        let selection = parse(Some("bytes=5-5"), 10);

        assert_eq!(
            selection,
            RangeSelection::Partial(ByteRange { start: 5, end: 5 })
        );
    }

    #[test]
    fn parses_bounded_range() {
        let selection = parse(Some("bytes=2-7"), 20);

        assert_eq!(
            selection,
            RangeSelection::Partial(ByteRange { start: 2, end: 7 })
        );
    }

    #[test]
    fn unsatisfiable_ranges() {
        assert_eq!(
            parse(Some("bytes=100-"), 100),
            RangeSelection::Unsatisfiable
        );
        assert_eq!(parse(Some("bytes=-0"), 100), RangeSelection::Unsatisfiable);
    }

    #[test]
    fn clamps_end_past_the_file() {
        let selection = parse(Some("bytes=0-500"), 100);

        assert_eq!(
            selection,
            RangeSelection::Partial(ByteRange { start: 0, end: 99 })
        );
    }

    #[test]
    fn suffix_range_returns_last_bytes() {
        let selection = parse(Some("bytes=-500"), 100);

        assert_eq!(
            selection,
            RangeSelection::Partial(ByteRange { start: 0, end: 99 })
        );
    }

    #[test]
    fn ignores_non_byte_units_and_multiple_ranges() {
        assert_eq!(parse(Some("items=0-4"), 100), RangeSelection::Full);
        assert_eq!(parse(Some("bytes=0-4,10-20"), 100), RangeSelection::Full);
        assert_eq!(parse(Some("bytes"), 100), RangeSelection::Full);
        assert_eq!(parse(Some("bytes=abc-def"), 100), RangeSelection::Full);
    }
}
