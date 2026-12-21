use std::time::Instant;

const DEFAULT_LOADING_CHARS: [&str; 8] = ["⣻", "⣽", "⣾", "⣷", "⣯", "⣟", "⡿", "⢿"];

#[derive(Debug)]
pub struct ScanStatus {
    update_start: Option<Instant>,
}

#[allow(dead_code)]
impl ScanStatus {
    pub fn new(update_start: Option<Instant>) -> Self {
        Self { update_start }
    }

    /// get updating symbol, this symbol rotates in set interval if the db is
    /// scanning
    pub fn get_str(&self) -> Option<&str> {
        let start = self.update_start?;
        let elapsed_secs = start.elapsed().as_millis() as usize / 250;
        let t =
            DEFAULT_LOADING_CHARS.get(elapsed_secs % DEFAULT_LOADING_CHARS.len()).unwrap_or(&"");
        Some(t)
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::{DEFAULT_LOADING_CHARS, ScanStatus};

    #[test]
    fn returns_none_when_not_scanning() {
        let status = ScanStatus::new(None);
        assert_eq!(status.get_str(), None);
    }

    #[test]
    fn returns_known_loading_char_when_scanning() {
        let status = ScanStatus::new(Some(Instant::now()));
        let got = status
            .get_str()
            .expect("expected loading char while scanning");
        assert!(DEFAULT_LOADING_CHARS.contains(&got));
    }

    #[test]
    fn rotates_with_elapsed_time_buckets() {
        let start = Instant::now()
            .checked_sub(Duration::from_millis(250))
            .expect("expected valid instant when subtracting 250ms");
        let status = ScanStatus::new(Some(start));
        let got = status
            .get_str()
            .expect("expected loading char while scanning");

        assert_eq!(got, DEFAULT_LOADING_CHARS[1]);
    }
}
