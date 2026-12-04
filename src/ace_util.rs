//! Text helpers shared by the boundaries and search modules.

use openidea_plugin::{Position, Range, text};

/// The character at a byte offset, if the offset is a character boundary.
pub(crate) fn char_at(text: &str, byte: usize) -> Option<char> {
    text.get(byte..)?.chars().next()
}

/// The byte offset immediately after the character starting at `byte`.
pub(crate) fn next_byte(text: &str, byte: usize) -> usize {
    char_at(text, byte).map_or(byte, |c| byte + c.len_utf8())
}

/// Whether `c` can be part of a word.
pub(crate) fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Whether `a` and `b` match, ignoring case when requested.
pub(crate) fn same_char(a: char, b: char, ignore_case: bool) -> bool {
    if ignore_case {
        a.to_lowercase().eq(b.to_lowercase())
    } else {
        a == b
    }
}

/// The half-open byte range of the word starting at `at`, bounded by `to`.
pub(crate) fn word_bytes(text: &str, at: usize, to: usize) -> (usize, usize) {
    let mut end = at;
    while end < to {
        let Some(c) = char_at(text, end) else {
            break;
        };
        if !is_word_char(c) {
            break;
        }
        end = next_byte(text, end);
    }
    (at, end)
}

/// The UTF-16 range of the word starting at `at`, bounded by `to`.
pub(crate) fn word_range(text: &str, at: usize, to: usize) -> Range {
    let (start, end) = word_bytes(text, at, to);
    Range::new(text::position(text, start), text::position(text, end))
}

/// A one-line preview of a match, at most 60 characters long.
pub(crate) fn preview(text: &str) -> String {
    let trimmed = text.trim();
    let short: String = trimmed.chars().take(60).collect();
    if trimmed.chars().count() > 60 {
        format!("{short}…")
    } else {
        short
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_range_counts_unicode_characters() {
        let text = "aé_bc xy";
        assert_eq!(
            word_range(text, 0, text.len()),
            Range::new(Position::new(0, 0), Position::new(0, 5))
        );
    }

    #[test]
    fn same_char_honors_ignore_case() {
        assert!(same_char('A', 'a', true));
        assert!(!same_char('A', 'a', false));
    }
}
