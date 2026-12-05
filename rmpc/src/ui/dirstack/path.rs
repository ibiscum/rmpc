#[derive(Debug, Default, Clone, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub struct Path(Vec<String>);

impl Path {
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn push(&mut self, segment: impl Into<String>) {
        self.0.push(segment.into());
    }

    pub fn pop(&mut self) -> Option<String> {
        self.0.pop()
    }

    pub fn join(&self, segment: impl Into<String>) -> Path {
        let mut res = self.0.clone();
        res.push(segment.into());
        Self(res)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn as_slice(&self) -> &[String] {
        self.0.as_slice()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn starts_with(&self, other: &Path) -> bool {
        self.as_slice().starts_with(other.as_slice())
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn starts_with(&self, other: &Path) -> bool {
        self.as_slice().starts_with(other.as_slice())
    }
}

impl std::fmt::Display for Path {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0.join("/"))
    }
}

impl From<String> for Path {
    fn from(value: String) -> Self {
        let mut res = Path::new();
        res.push(value);
        res
    }
}

impl From<&String> for Path {
    fn from(value: &String) -> Self {
        let mut res = Path::new();
        res.push(value);
        res
    }
}

impl From<&str> for Path {
    fn from(value: &str) -> Self {
        let mut res = Path::new();
        res.push(value);
        res
    }
}

impl From<Vec<String>> for Path {
    fn from(value: Vec<String>) -> Self {
        let mut res = Path::new();
        for val in value {
            res.push(val);
        }
        res
    }
}

impl From<&[&str]> for Path {
    fn from(value: &[&str]) -> Self {
        let mut res = Path::new();
        for val in value {
            res.push(val.to_owned());
        }
        res
    }
}

impl<const N: usize> From<[&str; N]> for Path {
    fn from(value: [&str; N]) -> Self {
        let mut res = Path::new();
        for val in value {
            res.push(val.to_owned());
        }
        res
    }
}

#[cfg(test)]
mod tests {
    use super::Path;

    #[test]
    fn from_str_keeps_input_as_single_segment() {
        let path = Path::from("a/b");

        assert_eq!(path.as_slice(), ["a/b"]);
    }

    #[test]
    fn from_array_creates_multiple_segments() {
        let path = Path::from(["a", "b"]);

        assert_eq!(path.as_slice(), ["a", "b"]);
    }

    #[test]
    fn join_returns_new_path_without_mutating_original() {
        let original = Path::from(["a"]);
        let joined = original.join("b");

        assert_eq!(original.as_slice(), ["a"]);
        assert_eq!(joined.as_slice(), ["a", "b"]);
    }

    #[test]
    fn join_chaining_preserves_segment_order() {
        let path = Path::new().join("a").join("b").join("c");

        assert_eq!(path.as_slice(), ["a", "b", "c"]);
    }

    #[test]
    fn starts_with_handles_empty_equal_and_mismatch_cases() {
        let path = Path::from(["a", "b"]);

        assert!(path.starts_with(&Path::new()));
        assert!(path.starts_with(&Path::from(["a", "b"])));
        assert!(!path.starts_with(&Path::from(["a", "b", "c"])));
        assert!(!path.starts_with(&Path::from(["a", "c"])));
    }

    #[test]
    fn display_joins_segments_with_slashes() {
        let path = Path::from(["a", "b", "c"]);

        assert_eq!(path.to_string(), "a/b/c");
    }

    #[test]
    fn display_of_empty_path_is_empty_string() {
        let path = Path::new();

        assert_eq!(path.to_string(), "");
    }
}
