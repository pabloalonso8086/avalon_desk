//! State of Claude Code in each terminal, as told by its hooks (`claude_hooks.rs`).
//!
//! The hook writes one file per event in the agents folder (`AVALON_AGENT_DIR`). This
//! module watches that folder, reads each new file, deletes it and passes the state to the
//! terminal it names (`Terminals::agent_state`), which sends it to the frontend.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use notify::{RecursiveMode, Watcher};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::macro_link::{self, GitActivity};
use crate::terminal::Terminals;

/// State of Claude Code in a terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AgentState {
    /// Session open, no request yet.
    Idle,
    /// Working on a request.
    Working,
    /// Waiting for the user (a permission or a question).
    Waiting,
    /// The request has finished.
    Done,
    /// Claude Code has exited.
    Ended,
}

/// One file written by the hook.
#[derive(Debug, Deserialize)]
pub struct AgentRecord {
    /// Id of the terminal session (`AVALON_TERMINAL_ID`), as text.
    pub terminal_id: String,
    /// New state of Claude. Missing in the records of Bash commands (`git`).
    #[serde(default)]
    pub state: Option<AgentState>,
    /// Milliseconds since the epoch, when the hook ran. Used to drop late events.
    pub ts: u64,
    /// A Bash command that may have created a branch or an issue (`macro_link.rs`).
    #[serde(default)]
    pub git: Option<GitActivity>,
}

/// Clears the folder of events left by a previous run and starts watching it.
pub fn start(app: AppHandle, dir: PathBuf) {
    for path in event_files(&dir) {
        let _ = fs::remove_file(path);
    }
    thread::spawn(move || {
        let (sender, receiver) = mpsc::channel();
        let mut watcher = match notify::recommended_watcher(sender) {
            Ok(watcher) => watcher,
            Err(error) => return eprintln!("Agent state: {error}"),
        };
        if let Err(error) = watcher.watch(&dir, RecursiveMode::NonRecursive) {
            return eprintln!("Agent state: {error}");
        }
        // Any change means "look at the folder": the files say everything.
        while receiver.recv().is_ok() {
            // Events come in bursts (create, rename…): read once per burst.
            while receiver.recv_timeout(Duration::from_millis(30)).is_ok() {}
            deliver(&app, &dir);
        }
    });
}

/// Reads, deletes and delivers the pending events, oldest first.
fn deliver(app: &AppHandle, dir: &Path) {
    let mut records: Vec<AgentRecord> = Vec::new();
    for path in event_files(dir) {
        let text = fs::read_to_string(&path);
        let _ = fs::remove_file(&path);
        if let Some(record) = text.ok().and_then(|text| parse(&text)) {
            records.push(record);
        }
    }
    records.sort_by_key(|record| record.ts);
    let terminals = app.state::<Terminals>();
    for record in records {
        let Ok(id) = record.terminal_id.trim().parse::<u32>() else {
            continue;
        };
        if let Some(state) = record.state {
            terminals.agent_state(id, state, record.ts);
        }
        if let Some(activity) = &record.git {
            macro_link::apply(app, id, activity);
        }
    }
}

/// Complete event files (`*.json`; the hook writes `*.tmp` and renames it).
fn event_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect()
}

fn parse(text: &str) -> Option<AgentRecord> {
    // PowerShell may add a BOM.
    serde_json::from_str(text.trim_start_matches('\u{FEFF}')).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_record_of_the_hook() {
        let record = parse("\u{FEFF}{\"terminal_id\":\"3\",\"state\":\"waiting\",\"ts\":1700000000000,\"session_id\":\"s\",\"transcript_path\":\"\"}").unwrap();
        assert_eq!(record.terminal_id, "3");
        assert_eq!(record.state, Some(AgentState::Waiting));
        assert_eq!(record.ts, 1_700_000_000_000);
        assert!(record.git.is_none());
    }

    #[test]
    fn parses_a_record_of_a_bash_command() {
        let record = parse(
            "{\"terminal_id\":\"3\",\"ts\":5,\"git\":{\"command\":\"git switch -c feat/x\",\"output\":\"\",\"branch\":\"feat/x\"}}",
        )
        .unwrap();
        assert_eq!(record.state, None);
        let git = record.git.unwrap();
        assert_eq!((git.command.as_str(), git.branch.as_str()), ("git switch -c feat/x", "feat/x"));
    }

    #[test]
    fn ignores_broken_records() {
        assert!(parse("{\"terminal_id\":\"3\",\"state\":\"dancing\",\"ts\":1}").is_none());
        assert!(parse("{").is_none());
    }
}
