//! One AceJump session: tag targets, search as the user types, and jump.
//!
//! One native search picker serves as the input: the plugin receives each
//! query while the picker is open and redraws the matches' tags live, with no
//! separate search dialog.

use std::collections::HashMap;

use openidea_plugin::{
    Error, Invocation, PickItem, PickPage, Project, Range, SymbolInfo, host, text,
};

use crate::ace_util::word_at;
use crate::boundaries::{Window, caret_window, document_window, window_from_lines};
use crate::config::{Config, JumpStyle, SearchScope};
use crate::input::Mode;
use crate::search::{self, Candidate};
use crate::view;

/// Marks targets, searches as the user types, then jumps to the chosen one.
pub(crate) fn jump(invocation: &Invocation, mode: Mode) -> Result<Option<String>, Error> {
    let config = Config::from_host();
    let editor = invocation.editor().ok_or("no editor is focused")?;
    let doc = editor.document()?;
    let selections = editor.selections()?;
    let selection = selections.first();
    let caret = selection
        .and_then(|r| text::offset(&doc.text, r.start))
        .unwrap_or(0);

    // The picker opens with the selected text or the word under the caret, so
    // the nearest match can be taken at once; typing a query replaces it.
    let initial_query = if mode.needs_query() {
        search_text(&doc.text, selection, caret).unwrap_or_default()
    } else {
        String::new()
    };
    let window = match config.search_scope {
        SearchScope::Document => document_window(&doc.text),
        SearchScope::Window => caret_window(&doc.text, caret, config.window_lines),
    };
    let path = editor.path();

    let mut latest = HashMap::new();
    let initial = tagged(
        &doc.text,
        caret,
        mode,
        &initial_query,
        &config,
        &window,
        &mut latest,
    );

    // Jump (`Ctrl+;`) can skip the list entirely. Line, Word and the other
    // modes always need it to choose a target.
    let style = match mode {
        Mode::Jump => config.jump_style,
        _ => JumpStyle::List,
    };
    if style != JumpStyle::List {
        match (style, initial_query.trim().is_empty()) {
            (JumpStyle::Direct, true) => {
                return Err("Select text or place the caret on a word to jump to".into());
            }
            (_, true) => {} // Smart: fall back to the list so a query can be typed.
            (style, false) => {
                let caret_position = text::position(&doc.text, caret);
                let others: Vec<&Candidate> = initial
                    .iter()
                    .filter(|c| caret_position < c.position || caret_position > c.decorated_end)
                    .collect();
                let direct = match (style, others.len()) {
                    (JumpStyle::Direct, 0) => {
                        return Err(format!("No other matches for “{initial_query}”").into());
                    }
                    (JumpStyle::Direct, _) | (JumpStyle::Smart, 1) => Some(others[0]),
                    _ => None,
                };
                if let Some(target) = direct {
                    let target = Range::new(target.position, target.position);
                    editor.set_selections(&[target])?;
                    editor.reveal(target)?;
                    return Ok(Some(format!(
                        "AceJump → {}:{}",
                        target.start.line + 1,
                        target.start.character + 1
                    )));
                }
            }
        }
    }

    view::draw_tags(&path, &initial);
    let _ = host::set_context("active", true);

    let picked = {
        let text = doc.text.clone();
        let path = path.clone();
        match host::pick_search(
            match mode.needs_query() {
                true => "AceJump: type to search",
                false => "AceJump: choose a target",
            },
            &view::pick_items(&initial),
            false,
            |query, _cursor| {
                let found = tagged(&text, caret, mode, query, &config, &window, &mut latest);
                view::draw_tags(&path, &found);
                Ok(PickPage {
                    items: view::pick_items(&found),
                    next: None,
                })
            },
        ) {
            Ok(picked) => picked,
            Err(err) => {
                view::clear();
                return Err(err);
            }
        }
    };
    view::clear();
    let Some(keys) = picked else {
        return Err(Error::Cancelled);
    };
    let key = keys.first().ok_or(Error::Cancelled)?;
    let target = latest
        .get(key)
        .cloned()
        .ok_or_else(|| Error::Invalid(format!("unknown AceJump target: {key}")))?;

    let selection = if mode.selects_word() {
        target.word
    } else {
        Range::new(target.position, target.position)
    };
    editor.set_selections(&[selection])?;
    editor.reveal(selection)?;

    Ok(Some(format!(
        "AceJump → {}:{}",
        target.position.line + 1,
        target.position.character + 1
    )))
}

/// Opens the declaration of the symbol under the caret (or in the selection).
/// One unique symbol opens at once; otherwise a search picker asks for a name.
pub(crate) fn declaration(invocation: &Invocation) -> Result<Option<String>, Error> {
    let project = invocation.project().ok_or("open a project first")?;
    let editor = invocation.editor().ok_or("no editor is focused")?;
    let doc = editor.document()?;
    let selections = editor.selections()?;
    let selection = selections.first();
    let caret = selection
        .and_then(|r| text::offset(&doc.text, r.start))
        .unwrap_or(0);

    let query = search_text(&doc.text, selection, caret).unwrap_or_default();
    let mut latest: Vec<SymbolInfo> = Vec::new();
    let initial = symbol_items(&project, &query, &mut latest)?;

    let index = if latest.len() == 1 {
        0
    } else {
        let picked = match host::pick_search(
            "AceJump: type a symbol name",
            &initial,
            false,
            |text, _cursor| {
                symbol_items(&project, text, &mut latest)
                    .map(|items| PickPage { items, next: None })
            },
        ) {
            Ok(picked) => picked,
            Err(err) => return Err(err),
        };
        let Some(keys) = picked else {
            return Err(Error::Cancelled);
        };
        let key = keys.first().ok_or(Error::Cancelled)?;
        key.parse()
            .map_err(|_| Error::Invalid(format!("unknown declaration: {key}")))?
    };
    let symbol = latest
        .get(index)
        .ok_or_else(|| Error::Invalid(format!("unknown declaration: {index}")))?;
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

/// Jumps to the nearest other occurrence of the selected text, or of the word
/// under the caret, without opening the picker (like Vim's `*`).
pub(crate) fn quick_jump(invocation: &Invocation) -> Result<Option<String>, Error> {
    let config = Config::from_host();
    let editor = invocation.editor().ok_or("no editor is focused")?;
    let doc = editor.document()?;
    let selections = editor.selections()?;
    let selection = selections.first();
    let caret = selection
        .and_then(|r| text::offset(&doc.text, r.start))
        .unwrap_or(0);

    let query = search_text(&doc.text, selection, caret).unwrap_or_default();
    if query.trim().is_empty() {
        return Err("Place the caret on a word or select text to jump".into());
    }
    let window = match config.search_scope {
        SearchScope::Document => document_window(&doc.text),
        SearchScope::Window => caret_window(&doc.text, caret, config.window_lines),
    };
    let caret_position = text::position(&doc.text, caret);
    let target = search::candidates(&doc.text, caret, Mode::Jump, &query, &config, &window)
        .into_iter()
        // Skip the occurrence the caret is on (or right after), so the jump
        // always moves somewhere else.
        .find(|c| caret_position < c.position || caret_position > c.decorated_end)
        .ok_or_else(|| Error::Failed(format!("No other matches for “{query}”")))?;

    let selection = Range::new(target.position, target.position);
    editor.set_selections(&[selection])?;
    editor.reveal(selection)?;
    Ok(Some(format!(
        "Quick Jump → {}:{}",
        target.position.line + 1,
        target.position.character + 1
    )))
}

/// EasyMotion: labels every word (or line start) in the visible editor. In
/// Vim's visual mode the chosen target extends the selection like a motion;
/// otherwise the caret moves there.
pub(crate) fn easy_motion(
    invocation: &Invocation,
    vim_mode: Option<&str>,
) -> Result<Option<String>, Error> {
    let config = Config::from_host();
    let editor = invocation.editor().ok_or("no editor is focused")?;
    let doc = editor.document()?;
    let selections = editor.selections()?;
    let selection = selections.first().copied();
    let anchor = selection
        .and_then(|r| text::offset(&doc.text, r.start))
        .unwrap_or(0);
    let head = selection
        .and_then(|r| text::offset(&doc.text, r.end))
        .unwrap_or(anchor);

    let window = match editor.visible_lines()? {
        Some((first, last)) => window_from_lines(&doc.text, first as usize, last as usize),
        None => caret_window(&doc.text, head, config.window_lines),
    };
    let path = editor.path();

    let mut latest = HashMap::new();
    let initial = tagged(
        &doc.text,
        head,
        Mode::EasyMotion,
        "",
        &config,
        &window,
        &mut latest,
    );
    if initial.is_empty() {
        return Err("No words in the visible editor".into());
    }
    view::draw_tags(&path, &initial);
    let _ = host::set_context("active", true);

    let picked = {
        let text = doc.text.clone();
        let path = path.clone();
        match host::pick_search(
            "AceJump: EasyMotion",
            &view::pick_items(&initial),
            false,
            |query, _cursor| {
                let found = tagged(
                    &text,
                    head,
                    Mode::EasyMotion,
                    query,
                    &config,
                    &window,
                    &mut latest,
                );
                view::draw_tags(&path, &found);
                Ok(PickPage {
                    items: view::pick_items(&found),
                    next: None,
                })
            },
        ) {
            Ok(picked) => picked,
            Err(err) => {
                view::clear();
                return Err(err);
            }
        }
    };
    view::clear();
    let Some(keys) = picked else {
        return Err(Error::Cancelled);
    };
    let key = keys.first().ok_or(Error::Cancelled)?;
    let target = latest
        .get(key)
        .cloned()
        .ok_or_else(|| Error::Invalid(format!("unknown EasyMotion target: {key}")))?;

    // Vim tells us visual mode; without it, a non-empty selection counts as
    // one. A known normal/insert mode always places the caret.
    let motion = match vim_mode {
        Some("visual") => Some(anchor),
        Some("normal" | "insert" | "replace") => None,
        _ => (anchor != head).then_some(anchor),
    };
    let selection = match motion {
        Some(anchor) => Range::new(text::position(&doc.text, anchor), target.position),
        None => Range::new(target.position, target.position),
    };
    editor.set_selections(&[selection])?;
    editor.reveal(selection)?;

    Ok(Some(format!(
        "EasyMotion → {}:{}",
        target.position.line + 1,
        target.position.character + 1
    )))
}

/// Candidate targets for `query`, tagged in distance order and recorded by key.
fn tagged(
    text: &str,
    caret: usize,
    mode: Mode,
    query: &str,
    config: &Config,
    window: &Window,
    latest: &mut HashMap<String, Candidate>,
) -> Vec<Candidate> {
    let mut found = search::candidates(text, caret, mode, query, config, window);
    search::assign_tags(&mut found, &config.alphabet);
    latest.clear();
    for candidate in &found {
        latest.insert(candidate.key(), candidate.clone());
    }
    found
}

/// Project symbols matching `query`, as picker rows keyed by page index.
fn symbol_items(
    project: &Project,
    query: &str,
    latest: &mut Vec<SymbolInfo>,
) -> Result<Vec<PickItem>, Error> {
    let symbols = match query.trim().is_empty() {
        true => Vec::new(),
        false => project.symbols(query.trim(), 100)?,
    };
    *latest = symbols;
    Ok(latest
        .iter()
        .enumerate()
        .map(|(i, s)| {
            PickItem::new(&i.to_string(), &s.name)
                .description(&format!("{} · {}", s.kind, s.location.path))
        })
        .collect())
}

/// The search string for one session: the selected text, else the word around
/// the caret.
fn search_text(text: &str, selection: Option<&Range>, caret: usize) -> Option<String> {
    if let Some(range) = selection {
        let start = text::offset(text, range.start)?;
        let end = text::offset(text, range.end)?;
        if start != end {
            let selected = text.get(start..end)?.trim();
            if !selected.is_empty() {
                return Some(selected.to_owned());
            }
        }
    }
    Some(word_at(text, caret).to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use openidea_plugin::mock::MockHost;
    use openidea_plugin::{Location, Plugin, Position};

    #[test]
    fn search_picker_types_and_jumps_to_the_typed_match() {
        let mock = MockHost::install();
        mock.open_editor(
            "/project/a.txt",
            "text",
            "alpha beta\ngamma delta\n",
            &[(0, 0, 0, 0)],
        );
        mock.queue_pick_query("gamma", None);
        mock.answer_next_prompt(Some(&["1:0"]));

        let mut plugin = crate::AceJump::default();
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
    fn jump_skips_the_list_when_one_other_match_exists() {
        let mock = MockHost::install();
        mock.open_editor("/project/a.txt", "text", "foo bar foo", &[(0, 0, 0, 0)]);
        // No picker answer: opening the list would be cancelled.
        let result = crate::AceJump::default()
            .run_command("jump", &mock.invocation(), None)
            .unwrap()
            .unwrap();
        assert_eq!(result, "AceJump → 1:9");
        assert_eq!(
            mock.revealed_ranges(),
            vec![Range::new(Position::new(0, 8), Position::new(0, 8))]
        );
    }

    #[test]
    fn jump_opens_the_list_when_several_matches_remain() {
        let mock = MockHost::install();
        mock.open_editor("/project/a.txt", "text", "foo foo foo", &[(0, 0, 0, 0)]);
        mock.answer_next_prompt(Some(&["0:4"]));

        crate::AceJump::default()
            .run_command("jump", &mock.invocation(), None)
            .unwrap();
        assert_eq!(
            mock.revealed_ranges(),
            vec![Range::new(Position::new(0, 4), Position::new(0, 4))]
        );
    }

    #[test]
    fn direct_jump_style_never_opens_the_list() {
        let mock = MockHost::install();
        mock.set_setting("jumpStyle", "\"direct\"");
        mock.open_editor("/project/a.txt", "text", "foo foo foo", &[(0, 0, 0, 0)]);

        crate::AceJump::default()
            .run_command("jump", &mock.invocation(), None)
            .unwrap();
        assert_eq!(
            mock.revealed_ranges(),
            vec![Range::new(Position::new(0, 4), Position::new(0, 4))]
        );
    }

    #[test]
    fn list_jump_style_always_opens_the_list() {
        let mock = MockHost::install();
        mock.set_setting("jumpStyle", "\"list\"");
        mock.open_editor("/project/a.txt", "text", "foo bar foo", &[(0, 0, 0, 0)]);
        mock.answer_next_prompt(None);

        assert_eq!(
            crate::AceJump::default().run_command("jump", &mock.invocation(), None),
            Err(Error::Cancelled)
        );
    }

    #[test]
    fn selection_is_used_as_the_initial_query() {
        let mock = MockHost::install();
        mock.open_editor("/project/a.txt", "text", "foo bar foo", &[(0, 4, 0, 7)]);
        mock.answer_next_prompt(Some(&["0:4"]));

        crate::AceJump::default()
            .run_command("jump", &mock.invocation(), None)
            .unwrap();
        assert_eq!(
            mock.revealed_ranges(),
            vec![Range::new(Position::new(0, 4), Position::new(0, 4))]
        );
    }

    #[test]
    fn document_scope_finds_matches_far_from_the_caret() {
        let mock = MockHost::install();
        mock.set_setting("windowLines", "1");
        mock.set_setting("searchScope", "\"document\"");
        mock.open_editor(
            "/project/a.txt",
            "text",
            "needle\nx\nx\nx\nx\nneedle\n",
            &[(0, 0, 0, 0)],
        );
        mock.answer_next_prompt(Some(&["5:0"]));

        crate::AceJump::default()
            .run_command("jump", &mock.invocation(), None)
            .unwrap();
        assert_eq!(
            mock.revealed_ranges(),
            vec![Range::new(Position::new(5, 0), Position::new(5, 0))]
        );
    }

    #[test]
    fn quick_jump_moves_to_the_next_occurrence() {
        let mock = MockHost::install();
        mock.open_editor("/project/a.txt", "text", "foo bar foo", &[(0, 0, 0, 0)]);

        let result = quick_jump(&mock.invocation()).unwrap().unwrap();
        assert_eq!(result, "Quick Jump → 1:9");
        assert_eq!(
            mock.revealed_ranges(),
            vec![Range::new(Position::new(0, 8), Position::new(0, 8))]
        );
    }

    #[test]
    fn quick_jump_uses_the_selected_text() {
        let mock = MockHost::install();
        mock.open_editor("/project/a.txt", "text", "foo bar foo bar", &[(0, 4, 0, 7)]);

        let result = quick_jump(&mock.invocation()).unwrap().unwrap();
        assert_eq!(result, "Quick Jump → 1:13");
        assert_eq!(
            mock.revealed_ranges(),
            vec![Range::new(Position::new(0, 12), Position::new(0, 12))]
        );
    }

    #[test]
    fn quick_jump_needs_a_word_or_selection() {
        let mock = MockHost::install();
        mock.open_editor("/project/a.txt", "text", "foo  bar", &[(0, 4, 0, 4)]);

        assert!(quick_jump(&mock.invocation()).is_err());
    }

    #[test]
    fn quick_jump_reports_when_there_is_no_other_match() {
        let mock = MockHost::install();
        mock.open_editor("/project/a.txt", "text", "only one", &[(0, 0, 0, 0)]);

        assert!(quick_jump(&mock.invocation()).is_err());
        assert!(mock.revealed_ranges().is_empty());
    }

    #[test]
    fn easy_motion_labels_only_the_visible_lines() {
        let mock = MockHost::install();
        mock.set_setting("easyMotion", "true");
        mock.open_editor(
            "/project/a.txt",
            "text",
            "alpha\nbeta\ngamma\n",
            &[(0, 0, 0, 0)],
        );
        mock.set_visible_lines(1, 1);
        mock.answer_next_prompt(Some(&["1:0"]));

        let result = crate::AceJump::default()
            .run_command("easymotion", &mock.invocation(), None)
            .unwrap()
            .unwrap();
        assert_eq!(result, "EasyMotion → 2:1");
        assert_eq!(
            mock.revealed_ranges(),
            vec![Range::new(Position::new(1, 0), Position::new(1, 0))]
        );
    }

    #[test]
    fn easy_motion_ignores_targets_outside_the_viewport() {
        let mock = MockHost::install();
        mock.set_setting("easyMotion", "true");
        mock.open_editor(
            "/project/a.txt",
            "text",
            "alpha\nbeta\ngamma\n",
            &[(0, 0, 0, 0)],
        );
        mock.set_visible_lines(1, 1);
        mock.answer_next_prompt(Some(&["0:0"]));

        assert!(matches!(
            crate::AceJump::default().run_command("easymotion", &mock.invocation(), None),
            Err(Error::Invalid(_))
        ));
        assert!(mock.revealed_ranges().is_empty());
    }

    #[test]
    fn easy_motion_extends_a_visual_selection() {
        let mock = MockHost::install();
        mock.set_setting("easyMotion", "true");
        mock.open_editor(
            "/project/a.txt",
            "text",
            "alpha beta gamma",
            &[(0, 0, 0, 5)],
        );
        mock.answer_next_prompt(Some(&["0:6"]));

        crate::AceJump::default()
            .run_command("easymotion", &mock.invocation(), None)
            .unwrap();
        assert_eq!(
            mock.revealed_ranges(),
            vec![Range::new(Position::new(0, 0), Position::new(0, 6))]
        );
    }

    #[test]
    fn easy_motion_known_normal_mode_places_the_caret() {
        let mock = MockHost::install();
        mock.open_editor(
            "/project/a.txt",
            "text",
            "alpha beta gamma",
            &[(0, 0, 0, 5)],
        );
        mock.answer_next_prompt(Some(&["0:6"]));

        easy_motion(&mock.invocation(), Some("normal")).unwrap();
        assert_eq!(
            mock.revealed_ranges(),
            vec![Range::new(Position::new(0, 6), Position::new(0, 6))]
        );
    }

    #[test]
    fn easy_motion_can_label_lines() {
        let mock = MockHost::install();
        mock.set_setting("easyMotion", "true");
        mock.set_setting("easyMotionTargets", "\"lines\"");
        mock.open_editor(
            "/project/a.txt",
            "text",
            "alpha\nbeta\ngamma\n",
            &[(0, 0, 0, 0)],
        );
        mock.answer_next_prompt(Some(&["1:0"]));

        crate::AceJump::default()
            .run_command("easymotion", &mock.invocation(), None)
            .unwrap();
        assert_eq!(
            mock.revealed_ranges(),
            vec![Range::new(Position::new(1, 0), Position::new(1, 0))]
        );
    }

    #[test]
    fn dismissed_picker_clears_the_tags() {
        let mock = MockHost::install();
        mock.set_setting("jumpStyle", "\"list\"");
        mock.open_editor("/project/a.txt", "text", "foo bar foo", &[(0, 0, 0, 0)]);
        mock.answer_next_prompt(None);

        let mut plugin = crate::AceJump::default();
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
        mock.answer_next_prompt(Some(&["0:0"]));

        crate::AceJump::default()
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
        mock.answer_next_prompt(Some(&["0:4"]));

        crate::AceJump::default()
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
        mock.answer_next_prompt(Some(&["0:0"]));

        crate::AceJump::default()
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
        mock.answer_next_prompt(Some(&["0:8"]));

        crate::AceJump::default()
            .run_command("forward", &mock.invocation(), None)
            .unwrap();
        assert_eq!(
            mock.revealed_ranges(),
            vec![Range::new(Position::new(0, 8), Position::new(0, 8))]
        );
    }

    #[test]
    fn declaration_mode_opens_the_unique_symbol_under_the_caret() {
        let mock = MockHost::install();
        mock.open_editor("/project/src/App.java", "text", "Main x\n", &[(0, 0, 0, 0)]);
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

        crate::AceJump::default()
            .run_command("declaration", &mock.invocation(), None)
            .unwrap();
        assert_eq!(
            mock.opened_locations(),
            vec![("/project/src/Main.java".into(), 3, 6)]
        );
    }

    #[test]
    fn declaration_picker_searches_as_the_user_types() {
        let mock = MockHost::install();
        mock.open_editor(
            "/project/src/App.java",
            "text",
            "alpha x\n",
            &[(0, 0, 0, 0)],
        );
        mock.set_symbols(
            "/project",
            vec![
                SymbolInfo {
                    name: "Main".into(),
                    kind: "class".into(),
                    container: None,
                    location: Location {
                        path: "/project/src/Main.java".into(),
                        range: Range::new(Position::new(3, 6), Position::new(3, 10)),
                    },
                },
                SymbolInfo {
                    name: "MainWidget".into(),
                    kind: "class".into(),
                    container: None,
                    location: Location {
                        path: "/project/src/MainWidget.java".into(),
                        range: Range::new(Position::new(1, 0), Position::new(1, 10)),
                    },
                },
            ],
        );
        mock.queue_pick_query("Main", None);
        mock.answer_next_prompt(Some(&["0"]));

        crate::AceJump::default()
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
        mock.answer_next_prompt(Some(&["0:0"]));

        crate::AceJump::default()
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
        mock.answer_next_prompt(Some(&["0:0"]));

        crate::AceJump::default()
            .run_command("word", &mock.invocation(), None)
            .unwrap();
        assert_eq!(
            mock.revealed_ranges(),
            vec![Range::new(Position::new(0, 0), Position::new(0, 0))]
        );
    }
}
