//! Editor decorations and the picker that displays the tags.

use openidea_plugin::{Decoration, LogLevel, PickItem, Range, TextEditor, host};

use crate::search::Candidate;

/// Decoration set used for one batch of tags.
const TAG_SET: &str = "acejump.tags";

/// Draws each tag next to its match in the focused editor.
pub(crate) fn draw_tags(editor: &TextEditor, candidates: &[Candidate]) {
    let decorations: Vec<Decoration> = candidates
        .iter()
        .map(|c| Decoration {
            range: Range::new(c.position, c.decorated_end),
            style: "search".into(),
            hover: None,
            after: Some(format!(" {} ", c.tag)),
        })
        .collect();
    if let Err(e) = host::set_decorations(&editor.path(), TAG_SET, &decorations) {
        host::log(
            LogLevel::Warn,
            &format!("AceJump: could not draw tags: {e}"),
        );
    }
}

/// Picker rows: the key is the tag the user types to select a target.
pub(crate) fn pick_items(candidates: &[Candidate]) -> Vec<PickItem> {
    candidates
        .iter()
        .map(|c| {
            let label = format!("{}  {}", c.tag, c.label);
            PickItem::new(&c.tag, &label).description(&c.detail)
        })
        .collect()
}

/// Removes tags and the context key that binds Escape to the clear command.
pub(crate) fn clear() {
    let _ = host::clear_decorations(TAG_SET);
    let _ = host::set_context("active", false);
}

#[cfg(test)]
mod tests {
    use super::*;
    use openidea_plugin::Position;

    #[test]
    fn picker_rows_are_keyed_by_tag() {
        let candidates = vec![Candidate {
            tag: "j".into(),
            position: Position::new(1, 2),
            decorated_end: Position::new(1, 3),
            word: Range::default(),
            label: "foo".into(),
            detail: "2:3 · foo".into(),
        }];
        let items = pick_items(&candidates);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].key, "j");
        assert_eq!(items[0].label, "j  foo");
    }
}
