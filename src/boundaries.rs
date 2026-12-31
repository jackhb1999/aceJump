//! The slice of a document AceJump searches: lines around the caret.

/// A line's byte range, excluding its line terminator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LineSpan {
    pub start: usize,
    pub end: usize,
}

/// An inclusive line range and the byte offsets it covers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Window {
    pub first_line: usize,
    pub last_line: usize,
    pub from: usize,
    pub to: usize,
}

/// Byte ranges of every line in `text`, including an empty final line.
pub(crate) fn line_spans(text: &str) -> Vec<LineSpan> {
    let mut spans = Vec::new();
    let mut start = 0;
    for (i, byte) in text.bytes().enumerate() {
        if byte == b'\n' {
            let mut end = i;
            if end > start && text.as_bytes()[end - 1] == b'\r' {
                end -= 1;
            }
            spans.push(LineSpan { start, end });
            start = i + 1;
        }
    }
    spans.push(LineSpan {
        start,
        end: text.len(),
    });
    spans
}

/// The window of at most `window_lines` lines on each side of the caret.
pub(crate) fn caret_window(text: &str, caret: usize, window_lines: usize) -> Window {
    let spans = line_spans(text);
    let caret_line = spans
        .iter()
        .position(|span| caret >= span.start && caret <= span.end)
        .unwrap_or(0);
    let first_line = caret_line.saturating_sub(window_lines);
    let last_line = (caret_line + window_lines + 1).min(spans.len());
    Window {
        first_line,
        last_line,
        from: spans[first_line].start,
        to: spans[last_line - 1].end,
    }
}

/// The window covering `first_line..=last_line` of the document, clamped to it.
pub(crate) fn window_from_lines(text: &str, first_line: usize, last_line: usize) -> Window {
    let spans = line_spans(text);
    let last_index = spans.len() - 1;
    let first = first_line.min(last_index);
    let end = last_line.max(first).min(last_index) + 1;
    Window {
        first_line: first,
        last_line: end,
        from: spans[first].start,
        to: spans[end - 1].end,
    }
}

/// The whole document as a window, for document-wide searches.
pub(crate) fn document_window(text: &str) -> Window {
    Window {
        first_line: 0,
        last_line: usize::MAX,
        from: 0,
        to: text.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_spans_drop_line_terminators() {
        let spans = line_spans("a\r\nb\n");
        assert_eq!(
            spans,
            vec![
                LineSpan { start: 0, end: 1 },
                LineSpan { start: 3, end: 4 },
                LineSpan { start: 5, end: 5 },
            ]
        );
    }

    #[test]
    fn caret_window_is_bounded_by_the_document() {
        let text = "one\ntwo\nthree\nfour\n";
        assert_eq!(
            caret_window(text, 0, 1),
            Window {
                first_line: 0,
                last_line: 2,
                from: 0,
                to: 7,
            }
        );
    }

    #[test]
    fn document_window_covers_the_whole_text() {
        let text = "one\ntwo\n";
        assert_eq!(
            document_window(text),
            Window {
                first_line: 0,
                last_line: usize::MAX,
                from: 0,
                to: text.len(),
            }
        );
    }

    #[test]
    fn visible_line_window_is_clamped_to_the_document() {
        let text = "a\nb\nc\n";
        assert_eq!(
            window_from_lines(text, 1, 1),
            Window {
                first_line: 1,
                last_line: 2,
                from: 2,
                to: 3,
            }
        );
        assert_eq!(
            window_from_lines(text, 100, 200),
            Window {
                first_line: 3,
                last_line: 4,
                from: 6,
                to: 6,
            }
        );
    }
}
