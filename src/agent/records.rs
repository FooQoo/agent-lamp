//! What only the agents' own files tell: a chat's name, and who answers when Codex
//! asks for permission. Their format is not a public interface: when it changes, the
//! board shows the folder instead, and takes every question for one to the person.

use std::fs::File;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use serde_json::Value;

const TAIL: u64 = 8_000_000;

/// Claude Code notes the chat's name in the transcript.
pub(super) fn claude_title(path: &str) -> Option<String> {
    let path = match path.strip_prefix("~/") {
        Some(rest) => home()?.join(rest),
        None => path.into(),
    };
    newest_title(&tail(&path)?)
}

/// Codex appends every new name of a chat to one index file.
pub(super) fn codex_title(session: &str) -> Option<String> {
    let codex = std::env::var_os("CODEX_HOME")
        .map(PathBuf::from)
        .or_else(|| Some(home()?.join(".codex")))?;
    indexed_title(&tail(&codex.join("session_index.jsonl"))?, session)
}

/// Codex notes the settings of every turn in the transcript, among them who decides
/// about permissions: the person, or a reviewer of its own.
pub(super) fn codex_reviews_itself(transcript: &str) -> bool {
    File::open(transcript)
        .is_ok_and(|file| reviewer(BufReader::new(file)).as_deref() == Some("auto_review"))
}

/// Who decides in the newest turn. A turn can go on for many megabytes after its
/// record, so this reads the whole transcript, one line at a time.
fn reviewer(mut transcript: impl BufRead) -> Option<String> {
    const TYPE: &[u8] = b"\"turn_context\"";
    let (mut line, mut newest) = (Vec::new(), Vec::new());
    while transcript.read_until(b'\n', &mut line).ok()? > 0 {
        // The type is among the first fields of a record.
        if line.windows(TYPE.len()).take(200).any(|w| w == TYPE) {
            std::mem::swap(&mut line, &mut newest);
        }
        line.clear();
    }
    let record: Value = serde_json::from_slice(&newest).ok()?;
    let turn = record["type"] == "turn_context";
    let reviewer = record["payload"]["approvals_reviewer"].as_str()?;
    turn.then(|| reviewer.to_owned())
}

fn home() -> Option<PathBuf> {
    // Windows has only the second one, unless a Unix shell adds the first.
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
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
    fn the_newest_turn_says_who_decides_about_permissions() {
        let turn = |who: &str| {
            format!(r#"{{"type":"turn_context","payload":{{"approvals_reviewer":"{who}"}}}}"#)
        };
        let chat = format!(
            r#"{{"type":"response_item","payload":{{"text":"{}"}}}}"#,
            "turn_context ".repeat(1000)
        );
        let read = |lines: &[&str]| reviewer(lines.join("\n").as_bytes());
        let (person, itself) = (turn("user"), turn("auto_review"));
        assert_eq!(
            read(&[&person, &itself, &chat, &chat]).as_deref(),
            Some("auto_review")
        );
        assert_eq!(
            read(&[&itself, &person, &chat, "cut off"]).as_deref(),
            Some("user")
        );
        assert_eq!(read(&[&chat]), None);
        assert!(!codex_reviews_itself("/nonexistent/t.jsonl"));
    }

    #[test]
    fn a_missing_transcript_has_no_name() {
        assert_eq!(claude_title("/nonexistent/t.jsonl"), None);
    }
}
