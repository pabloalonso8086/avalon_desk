//! Terminals of the minion: each session is a pseudo console (ConPTY on Windows) running
//! PowerShell in a folder. The output goes to the frontend through a channel; the input,
//! resizes and closing come from commands.
//!
//! When the shell exits, an `Exit` event is sent. The session stays registered until
//! `close` (dropping the pseudo console is what ends the output reader on Windows).
//!
//! The shell gets `AVALON_TERMINAL_ID` (the session id) and `AVALON_AGENT_DIR` (the agents
//! folder): the Claude Code hooks use them to report the state of Claude in this terminal
//! (`claude_hooks.rs`, `agent_state.rs`), which is sent as an `Agent` event.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::thread;

use portable_pty::{native_pty_system, ChildKiller, CommandBuilder, MasterPty, PtySize};
use serde::Serialize;
use tauri::ipc::Channel;

use crate::agent_state::AgentState;

#[cfg(windows)]
const SHELL: &str = "powershell.exe";
#[cfg(not(windows))]
const SHELL: &str = "/bin/sh";

/// The folder of the terminal does not exist.
pub const ERROR_NO_FOLDER: &str = "terminal_no_folder";
/// No open session with that id.
pub const ERROR_NOT_FOUND: &str = "terminal_not_found";

/// Event sent to the frontend.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum TerminalEvent {
    Output { data: String },
    Exit,
    /// State of Claude Code in the terminal changed.
    Agent { state: AgentState },
}

struct Session {
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    killer: Box<dyn ChildKiller + Send + Sync>,
    events: Channel<TerminalEvent>,
    /// Time of the last Claude state delivered (ms), to drop late ones.
    agent_ts: u64,
    /// Macro whose work runs in the terminal (the last one that sent it a command): the
    /// branches and issues Claude creates there are linked to it (`macro_link.rs`).
    macro_id: Option<i64>,
}

/// Open sessions, by id.
pub struct Terminals {
    next_id: AtomicU32,
    sessions: Mutex<HashMap<u32, Session>>,
    /// Folder where the Claude Code hooks write their events.
    agent_dir: PathBuf,
}

fn to_message(error: impl std::fmt::Display) -> String {
    error.to_string()
}

fn size(cols: u16, rows: u16) -> PtySize {
    PtySize {
        rows: rows.max(1),
        cols: cols.max(1),
        pixel_width: 0,
        pixel_height: 0,
    }
}

impl Terminals {
    pub fn new(agent_dir: PathBuf) -> Self {
        Self { next_id: AtomicU32::new(0), sessions: Mutex::new(HashMap::new()), agent_dir }
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<u32, Session>> {
        self.sessions.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Opens a shell in `cwd` and returns the id of the session.
    pub fn open(&self, cwd: &Path, cols: u16, rows: u16, events: Channel<TerminalEvent>) -> Result<u32, String> {
        if !cwd.is_dir() {
            return Err(ERROR_NO_FOLDER.to_string());
        }
        let pair = native_pty_system().openpty(size(cols, rows)).map_err(to_message)?;
        let id = self.next_id.fetch_add(1, Ordering::Relaxed) + 1;
        let mut command = CommandBuilder::new(SHELL);
        #[cfg(windows)]
        command.arg("-NoLogo");
        command.cwd(cwd);
        command.env("AVALON_TERMINAL_ID", id.to_string());
        command.env("AVALON_AGENT_DIR", &self.agent_dir);
        let mut child = pair.slave.spawn_command(command).map_err(to_message)?;
        drop(pair.slave);

        let mut reader = pair.master.try_clone_reader().map_err(to_message)?;
        let writer = pair.master.take_writer().map_err(to_message)?;
        let killer = child.clone_killer();

        let output = events.clone();
        let session_events = events.clone();
        thread::spawn(move || {
            let mut decoder = Utf8Decoder::default();
            let mut buffer = [0u8; 8192];
            loop {
                match reader.read(&mut buffer) {
                    Ok(0) | Err(_) => break,
                    Ok(read) => {
                        let data = decoder.decode(&buffer[..read]);
                        if !data.is_empty() && output.send(TerminalEvent::Output { data }).is_err() {
                            break;
                        }
                    }
                }
            }
        });
        thread::spawn(move || {
            let _ = child.wait();
            let _ = events.send(TerminalEvent::Exit);
        });

        self.lock().insert(
            id,
            Session { master: pair.master, writer, killer, events: session_events, agent_ts: 0, macro_id: None },
        );
        Ok(id)
    }

    /// Sends typed text (or control sequences) to the shell.
    pub fn write(&self, id: u32, data: &str) -> Result<(), String> {
        let mut sessions = self.lock();
        let session = sessions.get_mut(&id).ok_or(ERROR_NOT_FOUND)?;
        session.writer.write_all(data.as_bytes()).map_err(to_message)?;
        session.writer.flush().map_err(to_message)
    }

    /// Adapts the pseudo console to the visible size, in characters.
    pub fn resize(&self, id: u32, cols: u16, rows: u16) -> Result<(), String> {
        let sessions = self.lock();
        let session = sessions.get(&id).ok_or(ERROR_NOT_FOUND)?;
        session.master.resize(size(cols, rows)).map_err(to_message)
    }

    /// Sends the state of Claude Code in a session to the frontend. States older than the
    /// last one delivered, and unknown ids, are ignored.
    pub fn agent_state(&self, id: u32, state: AgentState, ts: u64) {
        let mut sessions = self.lock();
        let Some(session) = sessions.get_mut(&id) else {
            return;
        };
        if ts < session.agent_ts {
            return;
        }
        session.agent_ts = ts;
        let _ = session.events.send(TerminalEvent::Agent { state });
    }

    /// Ends the shell (if still running) and forgets the session. Unknown ids are ignored.
    /// Links the session to a macro (see `Session::macro_id`).
    pub fn link(&self, id: u32, macro_id: i64) -> Result<(), String> {
        let mut sessions = self.lock();
        let session = sessions.get_mut(&id).ok_or(ERROR_NOT_FOUND)?;
        session.macro_id = Some(macro_id);
        Ok(())
    }

    /// Macro linked to the session, if any.
    pub fn linked_macro(&self, id: u32) -> Option<i64> {
        self.lock().get(&id).and_then(|session| session.macro_id)
    }

    /// After merging macro `from` into `into`, the sessions of `from` belong to `into`.
    pub fn relink(&self, from: i64, into: i64) {
        for session in self.lock().values_mut() {
            if session.macro_id == Some(from) {
                session.macro_id = Some(into);
            }
        }
    }

    pub fn close(&self, id: u32) {
        if let Some(mut session) = self.lock().remove(&id) {
            let _ = session.killer.kill();
        }
    }
}

/// Turns the output bytes into text. A character split between two reads is kept until
/// the next one; invalid bytes become U+FFFD.
#[derive(Default)]
struct Utf8Decoder {
    pending: Vec<u8>,
}

impl Utf8Decoder {
    fn decode(&mut self, bytes: &[u8]) -> String {
        self.pending.extend_from_slice(bytes);
        let mut text = String::new();
        loop {
            match std::str::from_utf8(&self.pending) {
                Ok(valid) => {
                    text.push_str(valid);
                    self.pending.clear();
                    return text;
                }
                Err(error) => {
                    let valid = error.valid_up_to();
                    text.push_str(&String::from_utf8_lossy(&self.pending[..valid]));
                    match error.error_len() {
                        // Incomplete character at the end: wait for the rest.
                        None => {
                            self.pending.drain(..valid);
                            return text;
                        }
                        Some(invalid) => {
                            text.push('\u{FFFD}');
                            self.pending.drain(..valid + invalid);
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_a_character_split_between_reads() {
        let mut decoder = Utf8Decoder::default();
        let bytes = "épica".as_bytes();
        assert_eq!(decoder.decode(&bytes[..1]), "");
        assert_eq!(decoder.decode(&bytes[1..]), "épica");
    }

    #[test]
    fn replaces_invalid_bytes() {
        let mut decoder = Utf8Decoder::default();
        assert_eq!(decoder.decode(&[b'a', 0xFF, b'b']), "a\u{FFFD}b");
    }
}
