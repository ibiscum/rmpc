#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(dead_code)]
pub enum QueuePosition {
    /// relative to the currently playing song; e.g. +0 moves to right after the
    /// current song
    RelativeAdd(usize),
    /// relative to the currently playing song; e.g. -0 moves to right before
    /// the current song
    RelativeSub(usize),
    Absolute(usize),
}

impl QueuePosition {
    #[must_use]
    pub fn as_mpd_str(&self) -> String {
        match self {
            QueuePosition::RelativeAdd(v) => format!("+{v}"),
            QueuePosition::RelativeSub(v) => format!("-{v}"),
            QueuePosition::Absolute(v) => format!("{v}"),
        }
    }
}

impl std::str::FromStr for QueuePosition {
    type Err = anyhow::Error;

    fn from_str(v: &str) -> anyhow::Result<Self> {
        let f =
            v.chars().nth(0).ok_or(anyhow::anyhow!("Invalid (empty) position string: '{v}'"))?;
        Ok(match f {
            '+' => QueuePosition::RelativeAdd(parse_subsequent(v)?),
            '-' => QueuePosition::RelativeSub(parse_subsequent(v)?),
            _ => Self::Absolute(v.parse()?),
        })
    }
}

fn parse_subsequent(v: &str) -> anyhow::Result<usize> {
    let rest = &v[1..];
    if rest.is_empty() {
        return Err(anyhow::anyhow!("Invalid position string: '{v}'. Please add a number."));
    }

    Ok(rest.parse()?)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn test_queue_position_fromstr() {
        assert_eq!("+0".parse::<QueuePosition>().unwrap(), QueuePosition::RelativeAdd(0));
        assert_eq!("-0".parse::<QueuePosition>().unwrap(), QueuePosition::RelativeSub(0));
        assert_eq!("-15".parse::<QueuePosition>().unwrap(), QueuePosition::RelativeSub(15));
        assert_eq!("0".parse::<QueuePosition>().unwrap(), QueuePosition::Absolute(0));
        assert_eq!("15".parse::<QueuePosition>().unwrap(), QueuePosition::Absolute(15));
    }

    #[test]
    fn test_queue_position_to_mpd_str() {
        assert_eq!(QueuePosition::RelativeAdd(3).as_mpd_str(), "+3");
        assert_eq!(QueuePosition::RelativeSub(7).as_mpd_str(), "-7");
        assert_eq!(QueuePosition::Absolute(12).as_mpd_str(), "12");
    }

    #[test]
    fn test_queue_position_fromstr_rejects_empty() {
        let err = "".parse::<QueuePosition>().unwrap_err().to_string();
        assert_eq!(err, "Invalid (empty) position string: ''");
    }

    #[test]
    fn test_queue_position_fromstr_rejects_sign_without_number() {
        let plus_err = "+".parse::<QueuePosition>().unwrap_err().to_string();
        assert_eq!(plus_err, "Invalid position string: '+'. Please add a number.");

        let minus_err = "-".parse::<QueuePosition>().unwrap_err().to_string();
        assert_eq!(minus_err, "Invalid position string: '-'. Please add a number.");
    }

    #[test]
    fn test_queue_position_fromstr_rejects_invalid_numbers() {
        assert!("+x".parse::<QueuePosition>().is_err());
        assert!("abc".parse::<QueuePosition>().is_err());
    }
}
