use std::ops::{Range, RangeInclusive};

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct SingleOrRange {
    pub start: usize,
    pub end: Option<usize>,
}

impl From<RangeInclusive<usize>> for SingleOrRange {
    fn from(value: RangeInclusive<usize>) -> Self {
        let start = *value.start();
        let end_exclusive = value
            .end()
            .checked_add(1)
            .expect("RangeInclusive end overflow while converting to exclusive range");
        Self::range(start, end_exclusive)
    }
}

impl From<Range<usize>> for SingleOrRange {
    fn from(value: Range<usize>) -> Self {
        Self::range(value.start, value.end)
    }
}

#[allow(dead_code)]
impl SingleOrRange {
    pub fn single(idx: usize) -> Self {
        Self { start: idx, end: None }
    }

    /// Creates a half-open range `[start, end)`.
    ///
    /// # Panics
    ///
    /// Panics if `end <= start`.
    pub fn range(start: usize, end: usize) -> Self {
        assert!(end > start, "Invalid range: expected end > start, got {start}..{end}");
        Self { start, end: Some(end) }
    }

    pub fn as_mpd_range(&self) -> String {
        if let Some(end) = self.end {
            format!("\"{}:{}\"", self.start, end)
        } else {
            format!("\"{}\"", self.start)
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn single_formats_as_single_index() {
        assert_eq!(SingleOrRange::single(7).as_mpd_range(), "\"7\"");
    }

    #[test]
    fn range_formats_as_exclusive_bounds() {
        assert_eq!(SingleOrRange::range(2, 5).as_mpd_range(), "\"2:5\"");
    }

    #[test]
    fn from_range_converts_to_exclusive_end() {
        let converted: SingleOrRange = (3..8).into();
        assert_eq!(converted, SingleOrRange::range(3, 8));
    }

    #[test]
    fn from_inclusive_range_converts_to_exclusive_end() {
        let converted: SingleOrRange = (3..=7).into();
        assert_eq!(converted, SingleOrRange::range(3, 8));
    }

    #[test]
    #[should_panic(expected = "RangeInclusive end overflow while converting to exclusive range")]
    fn from_inclusive_range_panics_on_end_overflow() {
        let _: SingleOrRange = (usize::MAX..=usize::MAX).into();
    }

    #[test]
    #[should_panic(expected = "Invalid range: expected end > start")]
    fn range_rejects_empty_range() {
        let _ = SingleOrRange::range(4, 4);
    }

    #[test]
    #[should_panic(expected = "Invalid range: expected end > start")]
    fn range_rejects_inverted_range() {
        let _ = SingleOrRange::range(9, 2);
    }
}
