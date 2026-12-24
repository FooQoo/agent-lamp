//! The chat's name from the files the tools keep. Their format is not a public
//! interface: when it changes, the board shows the folder instead.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use serde_json::Value;

const TAIL: u64 = 8_000_000;

/// Claude Code notes the name in the transcript.
pub(super) fn from_transcript(path: &str) -> Option<String> {
    let path = match path.strip_prefix("~/") {
        Some(rest) => home()?.join(rest),
        None => path.into(),
    };
    newest_title(&tail(&path)?)
}

/// Codex appends every new name of a chat to one index file.
pub(super) fn from_codex_index(session: &str) -> Option<String> {
    let codex = std::env::var_os("CODEX_HOME")
        .map(PathBuf::from)
        .or_else(|| Some(home()?.join(".codex")))?;
    indexed_title(&tail(&codex.join("session_index.jsonl"))?, session)
}

/// Antigravity keeps the name in a small text file next to its transcripts:
/// `<data>/brain/<id>/...` and `<data>/annotations/<id>.pbtxt`.
pub(super) fn from_antigravity(transcript: &Path, conversation: &str) -> Option<String> {
    let brain = transcript.ancestors().find(|a| a.ends_with("brain"))?;
    let file = brain
        .parent()?
        .join("annotations")
        .join(format!("{conversation}.pbtxt"));
    annotated_title(&tail(&file)?)
}

/// The value of the top-level `title: "..."`, whose string may hold C escapes.
fn annotated_title(text: &[u8]) -> Option<String> {
    let start = text.windows(6).enumerate().find(|(i, w)| {
        w == b"title:" && (*i == 0 || !text[i - 1].is_ascii_alphanumeric() && text[i - 1] != b'_')
    })?;
    let mut rest = text[start.0 + 6..]
        .iter()
        .copied()
        .skip_while(|b| *b == b' ');
    if rest.next() != Some(b'"') {
        return None;
    }
    let mut out = Vec::new();
    let mut rest = rest.peekable();
    loop {
        match rest.next()? {
            b'"' => break,
            b'\\' => match rest.next()? {
                digit @ b'0'..=b'7' => {
                    let mut value = u32::from(digit - b'0');
                    for _ in 0..2 {
                        match rest.next_if(|b| (b'0'..=b'7').contains(b)) {
                            Some(digit) => value = value * 8 + u32::from(digit - b'0'),
                            None => break,
                        }
                    }
                    out.push(value as u8);
                }
                b'n' | b't' | b'r' => out.push(b' '),
                other => out.push(other),
            },
            other => out.push(other),
        }
    }
    let title = String::from_utf8(out).ok()?.trim().to_owned();
    (!title.is_empty()).then_some(title)
}

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

fn tail(path: &Path) -> Option<Vec<u8>> {
    let mut file = File::open(path).ok()?;
    let length = file.metadata().ok()?.len();
    file.seek(SeekFrom::Start(length.saturating_sub(TAIL)))
        .ok()?;
    let mut tail = Vec::new();
    file.take(TAIL).read_to_end(&mut tail).ok()?;
    Some(tail)
}

fn indexed_title(index: &[u8], session: &str) -> Option<String> {
    index
        .rsplit(|byte| *byte == b'\n')
        .filter_map(|line| serde_json::from_slice::<Value>(line).ok())
        .find(|record| record["id"] == session)
        .and_then(|record| Some(record["thread_name"].as_str()?.trim().to_owned()))
        .filter(|name| !name.is_empty())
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
    use super::*;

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

    #[test]
    fn codex_names_come_from_the_newest_record_of_the_chat() {
        let index = br#"{"id":"a","thread_name":"Old"}
{"id":"a","thread_name":"New"}
{"id":"b","thread_name":"Other"}
"#;
        assert_eq!(indexed_title(index, "a").as_deref(), Some("New"));
        assert_eq!(indexed_title(index, "c"), None);
    }

    #[test]
    fn antigravity_names_are_read_from_their_text_format() {
        let read = |text: &str| annotated_title(text.as_bytes());
        let whole = "title:\"List \\\"files\\\"\"  last_user_view_time:{seconds:1}";
        assert_eq!(read(whole).as_deref(), Some("List \"files\""));
        assert_eq!(
            read("marked:false title: \"日本語\"").as_deref(),
            Some("日本語")
        );
        assert_eq!(read("title:\"\\346\\227\\245\"").as_deref(), Some("日"));
        assert_eq!(read("subtitle:\"x\""), None);
        assert_eq!(read("title:\"\""), None);
        assert_eq!(read("title:\"cut off"), None);
    }

    #[test]
    fn antigravity_keeps_the_name_beside_the_transcripts() {
        let dir = std::env::temp_dir().join(format!("agent-lamp-title-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("annotations")).unwrap();
        std::fs::write(dir.join("annotations/c1.pbtxt"), "title:\"Chat\"").unwrap();
        let transcript = dir.join("brain/c1/.system_generated/logs/transcript_full.jsonl");
        assert_eq!(from_antigravity(&transcript, "c1").as_deref(), Some("Chat"));
        assert_eq!(from_antigravity(&transcript, "c2"), None);
        assert_eq!(
            from_antigravity(Path::new("/elsewhere/t.jsonl"), "c1"),
            None
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_transcript_has_no_name() {
        assert_eq!(from_transcript("/nonexistent/t.jsonl"), None);
    }
}
