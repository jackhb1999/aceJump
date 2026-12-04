//! Values from **Settings › Plugins › AceJump**.

use openidea_plugin::host;

const DEFAULT_ALPHABET: &str = "jkldfsa";
const DEFAULT_WINDOW_LINES: usize = 80;
const DEFAULT_MAX_TAGS: usize = 49;

/// Settings read on every command, so edits take effect without a reload.
pub(crate) struct Config {
    pub window_lines: usize,
    pub alphabet: Vec<char>,
    pub max_tags: usize,
    pub smart_case: bool,
}

impl Config {
    /// Reads the current values from the IDE, falling back to schema defaults.
    pub(crate) fn from_host() -> Self {
        let window_lines = read_usize("windowLines", DEFAULT_WINDOW_LINES, 1, 500);
        let alphabet = normalize_alphabet(&host::setting_string("tagAlphabet").unwrap_or_default());
        let pairs = alphabet.len() * alphabet.len();
        let max_tags = read_usize("maxTags", DEFAULT_MAX_TAGS, 1, pairs);
        Self {
            window_lines,
            alphabet,
            max_tags,
            smart_case: host::setting_bool("smartCase").unwrap_or(true),
        }
    }
}

/// Reads a numeric setting and constrains it to `min..=max`.
fn read_usize(key: &str, default: usize, min: usize, max: usize) -> usize {
    let value = host::setting_number(key).unwrap_or(default as f64);
    (value as usize).clamp(min, max)
}

/// Keeps unique lowercase letters; uses the default when fewer than two remain.
fn normalize_alphabet(raw: &str) -> Vec<char> {
    let mut alphabet = Vec::new();
    for c in raw.chars() {
        if c.is_ascii_lowercase() && !alphabet.contains(&c) {
            alphabet.push(c);
        }
    }
    if alphabet.len() < 2 {
        alphabet = DEFAULT_ALPHABET.chars().collect();
    }
    alphabet
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alphabet_keeps_unique_lowercase_letters() {
        assert_eq!(normalize_alphabet("ajj!Kd"), vec!['a', 'j', 'd']);
    }

    #[test]
    fn invalid_alphabet_uses_the_default() {
        assert_eq!(
            normalize_alphabet("A!!"),
            DEFAULT_ALPHABET.chars().collect::<Vec<char>>()
        );
    }
}
