//! Commands exposed to the IDE.

use openidea_plugin::{Context, Error, Invocation, Plugin, host};

use crate::input::Mode;
use crate::{session, view};

const CLEAR: &str = "clear";
const SETTINGS: &str = "settings";
const DECLARATION: &str = "declaration";

/// The plugin's command handler, registered from the crate root.
#[derive(Default)]
pub struct AceJump;

impl Plugin for AceJump {
    fn activate(&mut self, _context: &Context) -> Result<(), Error> {
        view::clear();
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
            _ => {
                let mode =
                    Mode::from_id(id).ok_or_else(|| Error::NotFound(format!("command {id}")))?;
                session::jump(invocation, mode)
            }
        }
    }
}
