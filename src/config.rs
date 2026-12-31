//! Values from **Settings › Plugins › AceJump**.

use openidea_plugin::host;

const DEFAULT_ALPHABET: &str = "jkldfsa";
const DEFAULT_WINDOW_LINES: usize = 80;
const DEFAULT_MAX_TAGS: usize = 49;

/// Where a session looks for matches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SearchScope {
    /// Lines around the caret.
    Window,
    /// The whole document.
    Document,
}

/// What EasyMotion labels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EasyMotionTargets {
    /// The first character of every word.
    Words,
    /// The first non-blank character of every visible line.
    Lines,
}

/// How the Jump command (`Ctrl+;`) behaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum JumpStyle {
    /// Jump at once when there is exactly one other match; otherwise list.
    Smart,
    /// Always jump to the nearest other match, never list.
    Direct,
    /// Always open the search list.
    List,
}

/// Settings read on every command, so edits take effect without a reload.
pub(crate) struct Config {
    pub window_lines: usize,
    pub alphabet: Vec<char>,
    pub max_tags: usize,
    pub smart_case: bool,
    pub search_scope: SearchScope,
    pub easy_motion_targets: EasyMotionTargets,
    pub jump_style: JumpStyle,
}

impl Config {
    /// Reads the current values from the IDE, falling back to schema defaults.
    pub(crate) fn from_host() -> Self {
        let window_lines = read_usize("windowLines", DEFAULT_WINDOW_LINES, 1, 500);
        let alphabet = normalize_alphabet(&host::setting_string("tagAlphabet").unwrap_or_default());
        let pairs = alphabet.len() * alphabet.len();
        let max_tags = read_usize("maxTags", DEFAULT_MAX_TAGS, 1, pairs);
        let search_scope = match host::setting_string("searchScope").as_deref() {
            Some("document") => SearchScope::Document,
            _ => SearchScope::Window,
        };
        let easy_motion_targets = match host::setting_string("easyMotionTargets").as_deref() {
            Some("lines") => EasyMotionTargets::Lines,
            _ => EasyMotionTargets::Words,
        };
        let jump_style = match host::setting_string("jumpStyle").as_deref() {
            Some("direct") => JumpStyle::Direct,
            Some("list") => JumpStyle::List,
            _ => JumpStyle::Smart,
        };
        Self {
            window_lines,
            alphabet,
            max_tags,
            smart_case: host::setting_bool("smartCase").unwrap_or(true),
            search_scope,
            easy_motion_targets,
            jump_style,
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

    #[test]
    fn search_scope_reads_the_setting() {
        use openidea_plugin::mock::MockHost;

        let mock = MockHost::install();
        assert_eq!(Config::from_host().search_scope, SearchScope::Window);
        mock.set_setting("searchScope", "\"document\"");
        assert_eq!(Config::from_host().search_scope, SearchScope::Document);
        mock.set_setting("searchScope", "\"nonsense\"");
        assert_eq!(Config::from_host().search_scope, SearchScope::Window);
    }

    #[test]
    fn easy_motion_targets_read_the_setting() {
        use openidea_plugin::mock::MockHost;

        let mock = MockHost::install();
        assert_eq!(
            Config::from_host().easy_motion_targets,
            EasyMotionTargets::Words
        );
        mock.set_setting("easyMotionTargets", "\"lines\"");
        assert_eq!(
            Config::from_host().easy_motion_targets,
            EasyMotionTargets::Lines
        );
        mock.set_setting("easyMotionTargets", "\"nonsense\"");
        assert_eq!(
            Config::from_host().easy_motion_targets,
            EasyMotionTargets::Words
        );
    }

    #[test]
    fn jump_style_reads_the_setting() {
        use openidea_plugin::mock::MockHost;

        let mock = MockHost::install();
        assert_eq!(Config::from_host().jump_style, JumpStyle::Smart);
        mock.set_setting("jumpStyle", "\"direct\"");
        assert_eq!(Config::from_host().jump_style, JumpStyle::Direct);
        mock.set_setting("jumpStyle", "\"list\"");
        assert_eq!(Config::from_host().jump_style, JumpStyle::List);
        mock.set_setting("jumpStyle", "\"nonsense\"");
        assert_eq!(Config::from_host().jump_style, JumpStyle::Smart);
    }
}
