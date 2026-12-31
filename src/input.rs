//! Jump modes and how commands map to them.
//!
//! A mode decides whether its session needs a search query; the native search
//! picker collects the text.

/// The AceJump action the user invoked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    Jump,
    Target,
    Line,
    Word,
    Backward,
    Forward,
    Declaration,
    EasyMotion,
}

impl Mode {
    /// Maps a declared command id to its mode.
    pub(crate) fn from_id(id: &str) -> Option<Self> {
        Some(match id {
            "jump" => Self::Jump,
            "target" => Self::Target,
            "line" => Self::Line,
            "word" => Self::Word,
            "backward" => Self::Backward,
            "forward" => Self::Forward,
            "declaration" => Self::Declaration,
            "easymotion" => Self::EasyMotion,
            _ => return None,
        })
    }

    /// Whether this mode asks for a search string.
    pub(crate) fn needs_query(self) -> bool {
        matches!(
            self,
            Self::Jump | Self::Target | Self::Backward | Self::Forward | Self::Declaration
        )
    }

    /// Whether a jump selects the whole word instead of placing a caret.
    pub(crate) fn selects_word(self) -> bool {
        self == Self::Target
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_ids_map_to_modes() {
        assert_eq!(Mode::from_id("target"), Some(Mode::Target));
        assert_eq!(Mode::from_id("line"), Some(Mode::Line));
        assert_eq!(Mode::from_id("easymotion"), Some(Mode::EasyMotion));
        assert_eq!(Mode::from_id("unknown"), None);
    }

    #[test]
    fn modes_without_a_query_do_not_need_one() {
        assert!(!Mode::Line.needs_query());
        assert!(!Mode::Word.needs_query());
        assert!(!Mode::EasyMotion.needs_query());
        assert!(Mode::Jump.needs_query());
        assert!(Mode::Declaration.needs_query());
    }
}
