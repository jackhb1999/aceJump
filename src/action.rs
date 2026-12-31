//! Commands exposed to the IDE.

use openidea_plugin::{Context, Error, Event, EventKind, Invocation, Plugin, host};

use crate::input::Mode;
use crate::{session, view, vim};

const CLEAR: &str = "clear";
const SETTINGS: &str = "settings";
const DECLARATION: &str = "declaration";
const EASY_MOTION: &str = "easymotion";
const QUICK_JUMP: &str = "quickjump";

/// The plugin's command handler, registered from the crate root.
#[derive(Default)]
pub struct AceJump {
    /// The last Vim mode reported for this instance; unknown after a reclaim.
    vim_mode: Option<String>,
}

impl Plugin for AceJump {
    fn activate(&mut self, _context: &Context) -> Result<(), Error> {
        view::clear();
        let _ = host::subscribe(EventKind::InputModeChanged);
        Ok(())
    }

    fn deactivate(&mut self) {
        view::clear();
    }

    fn run_command(
        &mut self,
        id: &str,
        invocation: &Invocation,
        _argument: Option<&str>,
    ) -> Result<Option<String>, Error> {
        view::clear();
        match id {
            CLEAR => Ok(None),
            SETTINGS => {
                host::open_settings(None)?;
                Ok(None)
            }
            DECLARATION => session::declaration(invocation),
            QUICK_JUMP => session::quick_jump(invocation),
            EASY_MOTION => {
                // AceJump's search modes never depend on Vim mode; only
                // EasyMotion is gated by this setting.
                if !host::setting_bool("easyMotion").unwrap_or(false) {
                    return Err("EasyMotion is turned off in AceJump settings".into());
                }
                session::easy_motion(invocation, self.vim_mode.as_deref())
            }
            _ => {
                let mode =
                    Mode::from_id(id).ok_or_else(|| Error::NotFound(format!("command {id}")))?;
                session::jump(invocation, mode)
            }
        }
    }

    fn handle_events(&mut self, events: &[Event], _context: &Invocation) {
        for event in events {
            let Event::Other { kind, data } = event else {
                continue;
            };
            if kind != "input-mode-changed" {
                continue;
            }
            match vim::parse_mode(data) {
                Some(mode) if !mode.is_empty() => self.vim_mode = Some(mode),
                // Vim is disabled; forget any mode from earlier.
                Some(_) => self.vim_mode = None,
                None => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openidea_plugin::mock::MockHost;
    use openidea_plugin::{Position, Range};

    #[test]
    fn vim_mode_changes_are_remembered_and_cleared() {
        let mock = MockHost::install();
        let mut plugin = AceJump::default();
        plugin.handle_events(
            &[Event::Other {
                kind: "input-mode-changed".into(),
                data: r#"{"path":"/p/a.txt","mode":"visual"}"#.into(),
            }],
            &mock.invocation(),
        );
        assert_eq!(plugin.vim_mode.as_deref(), Some("visual"));

        plugin.handle_events(
            &[Event::Other {
                kind: "input-mode-changed".into(),
                data: r#"{"path":"/p/a.txt","mode":""}"#.into(),
            }],
            &mock.invocation(),
        );
        assert_eq!(plugin.vim_mode, None);
    }

    #[test]
    fn easy_motion_is_off_by_default() {
        let mock = MockHost::install();
        mock.open_editor("/project/a.txt", "text", "alpha beta", &[(0, 0, 0, 0)]);
        let mut plugin = AceJump::default();

        assert!(
            plugin
                .run_command("easymotion", &mock.invocation(), None)
                .is_err()
        );
    }

    #[test]
    fn easy_motion_can_be_disabled_without_affecting_acejump() {
        let mock = MockHost::install();
        mock.set_setting("easyMotion", "false");
        // A selection as Vim's visual mode would provide.
        mock.open_editor("/project/a.txt", "text", "foo bar foo", &[(0, 0, 0, 3)]);
        let mut plugin = AceJump::default();
        plugin.vim_mode = Some("visual".into());

        assert!(
            plugin
                .run_command("easymotion", &mock.invocation(), None)
                .is_err()
        );

        // AceJump still works in Vim (and with the default Smart Jump style it
        // moves to the other occurrence without opening a list).
        plugin
            .run_command("jump", &mock.invocation(), None)
            .unwrap();
        assert_eq!(
            mock.revealed_ranges(),
            vec![Range::new(Position::new(0, 8), Position::new(0, 8))]
        );
    }
}
