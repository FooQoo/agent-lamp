//! The chat's name from the end of the transcript. The transcript's format is
//! not a public interface: when it changes, the board shows the folder instead.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

use serde_json::Value;

const TAIL: u64 = 8_000_000;

pub(super) fn from_transcript(path: &str) -> Option<String> {
    let path = match path.strip_prefix("~/") {
        Some(rest) => format!("{}/{rest}", std::env::var("HOME").ok()?),
        None => path.to_owned(),
    };
    let mut file = File::open(path).ok()?;
    let length = file.metadata().ok()?.len();
    file.seek(SeekFrom::Start(length.saturating_sub(TAIL)))
        .ok()?;
    let mut tail = Vec::new();
    file.take(TAIL).read_to_end(&mut tail).ok()?;
    newest_title(&tail)
}

/// A name the user chose (`/rename`) wins over a generated one.
fn newest_title(tail: &[u8]) -> Option<String> {
    let mut generated = None;
    for line in tail.rsplit(|byte| *byte == b'\n') {
        // Both records are short; skipping long lines keeps this fast.
        if line.len() > 2_000 || !line.windows(7).any(|w| w == b"-title\"") {
            continue;
        }
        let Ok(record) = serde_json::from_slice::<Value>(line) else {
            continue;
        };
        let text = |key: &str| {
            record[key]
                .as_str()
                .map(str::trim)
                .filter(|t| !t.is_empty())
        };
        match record["type"].as_str() {
            Some("custom-title") => {
                if let Some(title) = text("customTitle") {
                    return Some(title.to_owned());
                }
            }
            Some("ai-title") if generated.is_none() => {
                generated = text("aiTitle").map(str::to_owned);
            }
            _ => {}
        }
    }
    generated
}

#[cfg(test)]
mod tests {
    use super::newest_title;

    #[test]
    fn the_newest_generated_title_is_used_unless_the_user_chose_one() {
        let old = r#"{"type":"ai-title","aiTitle":"Old"}"#;
        let new = r#"{"type":"ai-title","aiTitle":"New"}"#;
        let own = r#"{"type":"custom-title","customTitle":"Mine"}"#;
        let chat = r#"{"type":"user","message":"\"custom-title\""}"#;
        let read = |lines: &[&str]| newest_title(lines.join("\n").as_bytes());
        assert_eq!(read(&[old, new, chat]).as_deref(), Some("New"));
        assert_eq!(read(&[own, new]).as_deref(), Some("Mine"));
        assert_eq!(read(&[chat, "cut off"]), None);
    }
}
