pub trait StringExt {
    fn escape_regex_chars(&self) -> String;
    fn from_utf8_lossy_as_owned(v: Vec<u8>) -> String;
    fn trim_end_in_place(&mut self);
}

impl StringExt for String {
    fn escape_regex_chars(&self) -> String {
        let mut buf = String::with_capacity(self.len());
        for char in self.chars() {
            if char.is_regex_special_char() {
                buf.push('\\');
            }
            buf.push(char);
        }
        buf
    }

    fn from_utf8_lossy_as_owned(v: Vec<u8>) -> String {
        if let std::borrow::Cow::Owned(string) = String::from_utf8_lossy(&v) {
            string
        } else {
            // SAFETY: `String::from_utf8_lossy`'s guarantees valid utf8 when a
            // borrowed variant is returned. Owned value, meaning
            // invalid utf8, is handled above.
            unsafe { String::from_utf8_unchecked(v) }
        }
    }

    fn trim_end_in_place(&mut self) {
        let trimmed_len = str::trim_end(self).len();
        if trimmed_len < self.len() {
            self.truncate(trimmed_len);
        }
    }
}

pub trait CharExt {
    fn is_regex_special_char(&self) -> bool;
}

impl CharExt for char {
    fn is_regex_special_char(&self) -> bool {
        matches!(
            self,
            '\\' | '.'
                | '+'
                | '*'
                | '?'
                | '('
                | ')'
                | '|'
                | '['
                | ']'
                | '{'
                | '}'
                | '^'
                | '$'
                | '#'
                | '&'
                | '-'
                | '~'
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{CharExt, StringExt};

    #[test]
    fn escape_regex_chars_escapes_all_configured_special_chars() {
        let specials = ['\\', '.', '+', '*', '?', '(', ')', '|', '[', ']', '{', '}', '^', '$', '#', '&', '-', '~'];
        for ch in specials {
            let input = ch.to_string();
            assert_eq!(input.escape_regex_chars(), format!("\\{ch}"));
        }
    }

    #[test]
    fn escape_regex_chars_leaves_non_special_chars_unchanged() {
        let input = String::from("aZ0_é");
        assert_eq!(input.escape_regex_chars(), "aZ0_é");
    }

    #[test]
    fn escape_regex_chars_handles_mixed_input_without_reordering() {
        let input = String::from(r"a+b(c)[d]{e}|f^g$h.i\j-k~l#m&n?");
        assert_eq!(
            input.escape_regex_chars(),
            r"a\+b\(c\)\[d\]\{e\}\|f\^g\$h\.i\\j\-k\~l\#m\&n\?"
        );
    }

    #[test]
    fn char_regex_special_matrix_is_stable() {
        assert!('\\'.is_regex_special_char());
        assert!('~'.is_regex_special_char());
        assert!('#'.is_regex_special_char());
        assert!('-'.is_regex_special_char());

        assert!(!'a'.is_regex_special_char());
        assert!(!'0'.is_regex_special_char());
        assert!(!'_'.is_regex_special_char());
        assert!(!' '.is_regex_special_char());
    }

    #[test]
    fn from_utf8_lossy_as_owned_preserves_valid_utf8() {
        let got = String::from_utf8_lossy_as_owned("hello-é".as_bytes().to_vec());
        assert_eq!(got, "hello-é");
    }

    #[test]
    fn from_utf8_lossy_as_owned_replaces_invalid_utf8() {
        let got = String::from_utf8_lossy_as_owned(vec![b'f', b'o', 0x80, b'o']);
        assert_eq!(got, "fo�o");
    }

    #[test]
    fn from_utf8_lossy_as_owned_handles_empty_input() {
        let got = String::from_utf8_lossy_as_owned(Vec::new());
        assert_eq!(got, "");
    }

    #[test]
    fn trim_end_in_place_removes_trailing_whitespace_only() {
        let mut s = String::from("  hello \n\t");
        s.trim_end_in_place();
        assert_eq!(s, "  hello");
    }

    #[test]
    fn trim_end_in_place_is_noop_without_trailing_whitespace() {
        let mut s = String::from("hello");
        s.trim_end_in_place();
        assert_eq!(s, "hello");
    }

    #[test]
    fn trim_end_in_place_handles_unicode_whitespace() {
        let mut s = String::from("value\u{2003}");
        s.trim_end_in_place();
        assert_eq!(s, "value");
    }

    #[test]
    fn trim_end_in_place_turns_all_whitespace_into_empty_string() {
        let mut s = String::from(" \n\t\u{2003}");
        s.trim_end_in_place();
        assert_eq!(s, "");
    }
}
