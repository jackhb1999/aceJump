//! The editor's Vim mode, reported by `input-mode-changed`.

use serde::Deserialize;

#[derive(Deserialize)]
struct Payload {
    /// `normal`, `insert`, `visual`, `replace`, or empty when Vim is off.
    #[serde(default)]
    mode: String,
}

/// Parses the `input-mode-changed` payload. `None` means the payload is not
/// an object; an empty mode means Vim is disabled.
pub(crate) fn parse_mode(data: &str) -> Option<String> {
    serde_json::from_str::<Payload>(data)
        .ok()
        .map(|payload| payload.mode)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_mode_from_the_event_payload() {
        assert_eq!(
            parse_mode(r#"{"path":"a.txt","mode":"visual","sub":""}"#).as_deref(),
            Some("visual")
        );
        assert_eq!(
            parse_mode(r#"{"path":"a.txt","mode":""}"#).as_deref(),
            Some("")
        );
        assert_eq!(parse_mode("not json"), None);
    }
}
