//! Finding matches and assigning tags to them.

use openidea_plugin::{Position, Range, text};

use crate::ace_util::{
    char_at, is_word_char, next_byte, preview, same_char, word_bytes, word_range,
};
use crate::boundaries::{Window, line_spans};
use crate::config::Config;
use crate::input::Mode;

/// A text occurrence as half-open byte offsets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Match {
    pub start: usize,
    pub end: usize,
}

/// A tagged jump target shown in the editor and the picker.
#[derive(Clone, Debug)]
pub(crate) struct Candidate {
    pub tag: String,
    pub position: Position,
    pub decorated_end: Position,
    pub word: Range,
    pub label: String,
    pub detail: String,
}

/// Occurrences of `query` inside `window`.
///
/// Matching ignores case unless the query has uppercase letters and smart case
/// is enabled.
pub(crate) fn find_matches(
    text: &str,
    query: &str,
    window: &Window,
    smart_case: bool,
) -> Vec<Match> {
    let needle: Vec<char> = query.chars().collect();
    if needle.is_empty() {
        return Vec::new();
    }
    let ignore_case = !smart_case || !needle.iter().any(|c| c.is_uppercase());
    let mut found = Vec::new();
    let mut start = window.from;
    while start < window.to {
        let mut cursor = start;
        let mut matched = true;
        for &want in &needle {
            let Some(got) = char_at(text, cursor) else {
                matched = false;
                break;
            };
            if !same_char(want, got, ignore_case) {
                matched = false;
                break;
            }
            cursor = next_byte(text, cursor);
            if cursor > window.to {
                matched = false;
                break;
            }
        }
        if matched {
            found.push(Match { start, end: cursor });
        }
        start = next_byte(text, start);
    }
    found
}

/// Tag targets for `mode`, ordered by distance from the caret.
pub(crate) fn candidates(
    text: &str,
    caret: usize,
    mode: Mode,
    query: &str,
    config: &Config,
    window: &Window,
) -> Vec<Candidate> {
    let matches = match mode {
        Mode::Jump | Mode::Target | Mode::Backward | Mode::Forward => {
            search_matches(text, caret, mode, query, window, config)
        }
        Mode::Line => line_targets(text, caret, window),
        Mode::Word => word_targets(text, caret, window),
        Mode::Declaration => Vec::new(),
    };

    let mut seen = Vec::new();
    let mut result = Vec::new();
    for m in matches {
        if seen.contains(&m.start) {
            continue;
        }
        seen.push(m.start);
        if result.len() >= config.max_tags {
            break;
        }
        let word = if mode.selects_word() {
            word_range(text, m.start, window.to)
        } else {
            Range::new(text::position(text, m.start), text::position(text, m.start))
        };
        result.push(new_candidate(text, m, word));
    }
    result
}

/// Assigns one-letter tags when there are few targets, two letters otherwise.
pub(crate) fn assign_tags(candidates: &mut [Candidate], alphabet: &[char]) {
    let single = candidates.len() <= alphabet.len();
    for (i, item) in candidates.iter_mut().enumerate() {
        item.tag = if single {
            alphabet[i].to_string()
        } else {
            let first = alphabet[i / alphabet.len()];
            let second = alphabet[i % alphabet.len()];
            format!("{first}{second}")
        };
    }
}

fn search_matches(
    text: &str,
    caret: usize,
    mode: Mode,
    query: &str,
    window: &Window,
    config: &Config,
) -> Vec<Match> {
    let mut found = find_matches(text, query, window, config.smart_case);
    found.retain(|m| match mode {
        Mode::Backward => m.start < caret,
        Mode::Forward => m.start > caret,
        _ => true,
    });
    found.sort_by_key(|m| m.start.abs_diff(caret));
    found
}

fn line_targets(text: &str, caret: usize, window: &Window) -> Vec<Match> {
    let mut targets = Vec::new();
    for span in &line_spans(text)[window.first_line..window.last_line] {
        let first_non_blank = text[span.start..span.end]
            .char_indices()
            .find(|(_, c)| !c.is_whitespace())
            .map_or(span.start, |(i, _)| span.start + i);
        for start in [first_non_blank, span.start, span.end] {
            if start <= span.end {
                let end = next_byte(text, start).min(span.end);
                targets.push(Match { start, end });
            }
        }
    }
    targets.sort_by_key(|m| m.start.abs_diff(caret));
    targets
}

fn word_targets(text: &str, caret: usize, window: &Window) -> Vec<Match> {
    let mut targets = Vec::new();
    let mut start = window.from;
    while start < window.to {
        let Some(c) = char_at(text, start) else {
            break;
        };
        let previous = text[..start].chars().next_back();
        if is_word_char(c) && previous.is_none_or(|p| !is_word_char(p)) {
            let (_, end) = word_bytes(text, start, window.to);
            targets.push(Match { start, end });
        }
        start = next_byte(text, start);
    }
    targets.sort_by_key(|m| m.start.abs_diff(caret));
    targets
}

fn new_candidate(text: &str, m: Match, word: Range) -> Candidate {
    let position = text::position(text, m.start);
    let detail = format!(
        "{}:{} · {}",
        position.line + 1,
        position.character + 1,
        preview(&text[m.start..m.end])
    );
    Candidate {
        tag: String::new(),
        position,
        decorated_end: text::position(text, m.end),
        word,
        label: text[m.start..m.end].to_owned(),
        detail,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boundaries::caret_window;

    #[test]
    fn smart_case_controls_case_sensitivity() {
        let text = "Foo foo FOO";
        let window = caret_window(text, 0, 1);
        assert_eq!(find_matches(text, "foo", &window, true).len(), 3);
        assert_eq!(find_matches(text, "FOO", &window, true).len(), 1);
        assert_eq!(find_matches(text, "FOO", &window, false).len(), 3);
    }

    #[test]
    fn tags_use_one_letter_then_two_letters() {
        let mut candidates: Vec<Candidate> = (0..2).map(|_| new_candidate()).collect();
        assign_tags(&mut candidates, &['a', 'b']);
        let tags: Vec<&str> = candidates.iter().map(|c| c.tag.as_str()).collect();
        assert_eq!(tags, vec!["a", "b"]);

        let mut candidates: Vec<Candidate> = (0..3).map(|_| new_candidate()).collect();
        assign_tags(&mut candidates, &['a', 'b']);
        let tags: Vec<&str> = candidates.iter().map(|c| c.tag.as_str()).collect();
        assert_eq!(tags, vec!["aa", "ab", "ba"]);
    }

    fn new_candidate() -> Candidate {
        Candidate {
            tag: String::new(),
            position: Position::new(0, 0),
            decorated_end: Position::new(0, 1),
            word: Range::default(),
            label: "x".into(),
            detail: String::new(),
        }
    }
}
