//! One AceJump session: tag targets, choose one, and move the caret.

use openidea_plugin::{Error, Invocation, Location, PickItem, Range, SymbolInfo, host, text};

use crate::boundaries::caret_window;
use crate::config::Config;
use crate::input::{self, Mode};
use crate::search::{self, Candidate};
use crate::view;

/// Marks targets, waits for a tag, then jumps to the chosen target.
pub(crate) fn jump(invocation: &Invocation, mode: Mode) -> Result<Option<String>, Error> {
    let config = Config::from_host();
    let editor = invocation.editor().ok_or("no editor is focused")?;
    let doc = editor.document()?;
    let caret = editor
        .selections()?
        .first()
        .and_then(|r| text::offset(&doc.text, r.start))
        .unwrap_or(0);

    let query = input::read_query(mode)?.ok_or(Error::Cancelled)?;
    if mode.needs_query() && query.trim().is_empty() {
        return Err(Error::Cancelled);
    }

    let window = caret_window(&doc.text, caret, config.window_lines);
    let mut found = search::candidates(&doc.text, caret, mode, &query, &config, &window);
    if found.is_empty() {
        return Err(format!("No AceJump matches for “{query}”").into());
    }
    search::assign_tags(&mut found, &config.alphabet);
    view::draw_tags(&editor, &found);
    let _ = host::set_context("active", true);

    let picked = host::pick("AceJump: type a tag to jump", &view::pick_items(&found))?;
    let Some(key) = picked else {
        view::clear();
        return Err(Error::Cancelled);
    };
    let target = choose(&found, &key)?;

    let selection = if mode.selects_word() {
        target.word
    } else {
        Range::new(target.position, target.position)
    };
    let result = editor
        .set_selections(&[selection])
        .and_then(|()| editor.reveal(selection));
    view::clear();
    result?;

    Ok(Some(format!(
        "AceJump → {}:{}",
        target.position.line + 1,
        target.position.character + 1
    )))
}

/// Picks a symbol from the project index and opens its declaration.
pub(crate) fn declaration(invocation: &Invocation) -> Result<Option<String>, Error> {
    let project = invocation.project().ok_or("open a project first")?;
    let query = input::read_symbol()?.ok_or(Error::Cancelled)?;
    if query.trim().is_empty() {
        return Err(Error::Cancelled);
    }
    let symbols: Vec<SymbolInfo> = project.symbols(query.trim(), 100)?;
    if symbols.is_empty() {
        return Err(format!("No declarations found for “{query}”").into());
    }
    let items: Vec<PickItem> = symbols
        .iter()
        .enumerate()
        .map(|(i, s)| {
            PickItem::new(&i.to_string(), &s.name)
                .description(&format!("{} · {}", s.kind, s.location.path))
        })
        .collect();
    let key = host::pick("AceJump: pick a declaration", &items)?.ok_or(Error::Cancelled)?;
    let index: usize = key
        .parse()
        .map_err(|_| Error::Invalid(format!("unknown declaration: {key}")))?;
    let symbol = symbols
        .get(index)
        .ok_or_else(|| Error::Invalid(format!("unknown declaration: {key}")))?;
    host::open_location(
        &symbol.location.path,
        symbol.location.range.start.line,
        symbol.location.range.start.character,
    )?;
    Ok(Some(format!(
        "Declaration: {} ({})",
        symbol.name, symbol.kind
    )))
}

fn choose<'a>(candidates: &'a [Candidate], key: &str) -> Result<&'a Candidate, Error> {
    candidates
        .iter()
        .find(|c| c.tag == key)
        .ok_or_else(|| Error::Invalid(format!("unknown AceJump tag: {key}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use openidea_plugin::mock::MockHost;
    use openidea_plugin::{Plugin, Position};

    #[test]
    fn search_tags_and_jumps_to_the_caret_position() {
        let mock = MockHost::install();
        mock.open_editor(
            "/project/a.txt",
            "text",
            "alpha beta\ngamma delta\n",
            &[(0, 0, 0, 0)],
        );
        mock.answer_next_prompt(Some(&["gamma"]));
        mock.answer_next_prompt(Some(&["j"]));

        let mut plugin = crate::AceJump;
        let result = plugin
            .run_command("jump", &mock.invocation(), None)
            .unwrap()
            .unwrap();
        assert_eq!(result, "AceJump → 2:1");
        assert_eq!(
            mock.revealed_ranges(),
            vec![Range::new(Position::new(1, 0), Position::new(1, 0))]
        );
        assert!(mock.decorations().is_empty());
    }

    #[test]
    fn dismissed_picker_clears_the_tags() {
        let mock = MockHost::install();
        mock.open_editor("/project/a.txt", "text", "foo bar foo", &[(0, 0, 0, 0)]);
        mock.answer_next_prompt(Some(&["foo"]));
        mock.answer_next_prompt(None);

        let mut plugin = crate::AceJump;
        assert_eq!(
            plugin.run_command("jump", &mock.invocation(), None),
            Err(Error::Cancelled)
        );
        assert!(mock.decorations().is_empty());
        assert!(mock.revealed_ranges().is_empty());
    }

    #[test]
    fn target_mode_selects_the_whole_word() {
        let mock = MockHost::install();
        mock.open_editor("/project/a.txt", "text", "foo bar foo", &[(0, 0, 0, 0)]);
        mock.answer_next_prompt(Some(&["foo"]));
        mock.answer_next_prompt(Some(&["j"]));

        crate::AceJump
            .run_command("target", &mock.invocation(), None)
            .unwrap();
        assert_eq!(
            mock.revealed_ranges(),
            vec![Range::new(Position::new(0, 0), Position::new(0, 3))]
        );
    }

    #[test]
    fn line_mode_targets_first_non_whitespace_then_start_and_end() {
        let mock = MockHost::install();
        mock.open_editor(
            "/project/a.txt",
            "text",
            "    first\nsecond\n",
            &[(0, 4, 0, 4)],
        );
        mock.answer_next_prompt(Some(&["j"]));

        crate::AceJump
            .run_command("line", &mock.invocation(), None)
            .unwrap();
        assert_eq!(
            mock.revealed_ranges(),
            vec![Range::new(Position::new(0, 4), Position::new(0, 4))]
        );
    }

    #[test]
    fn word_mode_tags_word_starts_without_a_query() {
        let mock = MockHost::install();
        mock.open_editor("/project/a.txt", "text", "one two three", &[(0, 0, 0, 0)]);
        mock.answer_next_prompt(Some(&["j"]));

        crate::AceJump
            .run_command("word", &mock.invocation(), None)
            .unwrap();
        assert_eq!(
            mock.revealed_ranges(),
            vec![Range::new(Position::new(0, 0), Position::new(0, 0))]
        );
    }

    #[test]
    fn forward_search_only_tags_matches_after_the_caret() {
        let mock = MockHost::install();
        mock.open_editor("/project/a.txt", "text", "hit ... hit", &[(0, 0, 0, 0)]);
        mock.answer_next_prompt(Some(&["hit"]));
        mock.answer_next_prompt(Some(&["j"]));

        crate::AceJump
            .run_command("forward", &mock.invocation(), None)
            .unwrap();
        assert_eq!(
            mock.revealed_ranges(),
            vec![Range::new(Position::new(0, 8), Position::new(0, 8))]
        );
    }

    #[test]
    fn declaration_mode_opens_the_chosen_symbol() {
        let mock = MockHost::install();
        mock.set_symbols(
            "/project",
            vec![SymbolInfo {
                name: "Main".into(),
                kind: "class".into(),
                container: None,
                location: Location {
                    path: "/project/src/Main.java".into(),
                    range: Range::new(Position::new(3, 6), Position::new(3, 10)),
                },
            }],
        );
        mock.answer_next_prompt(Some(&["Main"]));
        mock.answer_next_prompt(Some(&["0"]));

        crate::AceJump
            .run_command("declaration", &mock.invocation(), None)
            .unwrap();
        assert_eq!(
            mock.opened_locations(),
            vec![("/project/src/Main.java".into(), 3, 6)]
        );
    }

    #[test]
    fn settings_control_window_size_and_tag_alphabet() {
        let mock = MockHost::install();
        mock.set_setting("windowLines", "1");
        mock.set_setting("tagAlphabet", "\"ab\"");
        mock.set_setting("maxTags", "2");
        mock.open_editor(
            "/project/a.txt",
            "text",
            "here\nline1\nline2\nfar away\n",
            &[(0, 0, 0, 0)],
        );
        mock.answer_next_prompt(Some(&["a"]));

        crate::AceJump
            .run_command("line", &mock.invocation(), None)
            .unwrap();
        let revealed = mock.revealed_ranges();
        assert_eq!(revealed.len(), 1);
        assert!(revealed[0].start.line <= 1);
    }

    #[test]
    fn invalid_tag_alphabet_falls_back_to_the_default() {
        let mock = MockHost::install();
        mock.set_setting("tagAlphabet", "\"A!!\"");
        mock.open_editor("/project/a.txt", "text", "one two", &[(0, 0, 0, 0)]);
        mock.answer_next_prompt(Some(&["j"]));

        crate::AceJump
            .run_command("word", &mock.invocation(), None)
            .unwrap();
        assert_eq!(
            mock.revealed_ranges(),
            vec![Range::new(Position::new(0, 0), Position::new(0, 0))]
        );
    }
}
