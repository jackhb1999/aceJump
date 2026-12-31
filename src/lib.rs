//! AceJump for OpenIDEA: tag matches in the current editor and jump to one.
//!
//! The package layout follows the original IntelliJ plugin: `action` holds the
//! commands, `boundaries` the search window, `config` the settings, `input` the
//! modes and prompts, `search` the matches and tags, `session` the jump flow,
//! and `view` the editor decorations and picker. `ace_util` holds shared text
//! helpers.

use openidea_plugin::register_plugin;

mod ace_util;
mod action;
mod boundaries;
mod config;
mod input;
mod search;
mod session;
mod view;
mod vim;

pub use action::AceJump;

register_plugin!(AceJump);
