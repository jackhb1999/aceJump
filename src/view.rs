//! Editor decorations and the picker that displays the tags.

use openidea_plugin::{Decoration, InlineLabel, LogLevel, PickItem, Range, host};

use crate::search::Candidate;

/// Highlights the matched ranges.
const MATCH_SET: &str = "acejump.matches";
/// The tag labels drawn over the matches.
const TAG_SET: &str = "acejump.tags";

/// Highlights each match and draws its tag over it. Labels cover the
/// characters under them instead of pushing the text aside, the way
/// AceJump and EasyMotion draw jump hints.
pub(crate) fn draw_tags(path: &str, candidates: &[Candidate]) {
    let matches: Vec<Decoration> = candidates
        .iter()
        .map(|c| Decoration {
            range: Range::new(c.position, c.decorated_end),
            style: "search".into(),
            hover: None,
            after: None,
        })
        .collect();
    if let Err(e) = host::set_decorations(path, MATCH_SET, &matches) {
        host::log(
            LogLevel::Warn,
            &format!("AceJump: could not highlight matches: {e}"),
        );
    }
    let labels: Vec<InlineLabel> = candidates
        .iter()
        .map(|c| InlineLabel {
            position: c.position,
            text: c.tag.clone(),
            colors: None,
        })
        .collect();
    if let Err(e) = host::set_inline_labels(path, TAG_SET, &labels) {
        host::log(
            LogLevel::Warn,
            &format!("AceJump: could not draw tags: {e}"),
        );
    }
}

/// Picker rows: the key is the match's position, so rows keep their identity
/// while the search picker replaces them with narrower results.
pub(crate) fn pick_items(candidates: &[Candidate]) -> Vec<PickItem> {
    candidates
        .iter()
        .map(|c| {
            let label = format!("{}  {}", c.tag, c.label);
            PickItem::new(&c.key(), &label).description(&c.detail)
        })
        .collect()
}

/// Removes tags, highlights and the context key that binds Escape to the
/// clear command.
pub(crate) fn clear() {
    let _ = host::clear_decorations(MATCH_SET);
    let _ = host::clear_decorations(TAG_SET);
    let _ = host::set_context("active", false);
}

#[cfg(test)]
mod tests {
    use super::*;
    use openidea_plugin::Position;
    use openidea_plugin::mock::MockHost;

    #[test]
    fn picker_rows_are_keyed_by_the_match_position() {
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
        assert_eq!(items[0].key, "1:2");
        assert_eq!(items[0].label, "j  foo");
    }

    #[test]
    fn tags_are_inline_labels_over_the_highlighted_match() {
        let mock = MockHost::install();
        mock.open_editor("/project/a.txt", "text", "alpha foo beta", &[]);
        let candidates = vec![Candidate {
            tag: "j".into(),
            position: Position::new(0, 6),
            decorated_end: Position::new(0, 9),
            word: Range::default(),
            label: "foo".into(),
            detail: "1:7 · foo".into(),
        }];

        draw_tags("/project/a.txt", &candidates);

        let labels = mock.inline_labels();
        let labels = labels
            .get(&("acejump.tags".into(), "/project/a.txt".into()))
            .expect("the inline tag labels");
        assert_eq!(labels[0].text, "j");
        assert_eq!(labels[0].position, Position::new(0, 6));

        let matches = mock.decorations();
        let matches = matches
            .get(&("acejump.matches".into(), "/project/a.txt".into()))
            .expect("the match highlight");
        assert_eq!(
            matches[0].range,
            Range::new(Position::new(0, 6), Position::new(0, 9))
        );
        assert_eq!(
            matches[0].after, None,
            "labels must not push the text aside"
        );
    }
}
