//! Keeps the machine awake (no sleep, display on) while Avalon is in the foreground or
//! Claude Code is working in some terminal. `Terminals` says when Claude starts or stops
//! working (`set_working`); the window events say when the app gains or loses the focus
//! (`set_focused`).
//!
//! The lock is held by a thread of its own: on Windows `keepawake` uses
//! `SetThreadExecutionState`, which belongs to the calling thread, so the lock must be
//! taken and released on the same thread. Commands, window events and the agents watcher
//! run on others.

use std::sync::mpsc::{self, Sender};
use std::sync::Mutex;
use std::thread;

use keepawake::KeepAwake;

/// Reasons to keep the machine awake.
#[derive(Default)]
struct Reasons {
    /// Claude Code is working in some terminal.
    working: bool,
    /// The window of Avalon has the focus.
    focused: bool,
}

pub struct KeepAwakeLock {
    reasons: Mutex<Reasons>,
    sender: Sender<bool>,
}

impl KeepAwakeLock {
    pub fn new() -> Self {
        let (sender, receiver) = mpsc::channel::<bool>();
        thread::spawn(move || {
            let mut lock: Option<KeepAwake> = None;
            while let Ok(wanted) = receiver.recv() {
                if wanted && lock.is_none() {
                    lock = keepawake::Builder::default()
                        .display(true)
                        .idle(true)
                        .reason("Avalon is in use or Claude Code is working")
                        .app_name("Avalon")
                        .app_reverse_domain("com.avalon.desktop")
                        .create()
                        .map_err(|error| eprintln!("Keep awake: {error}"))
                        .ok();
                } else if !wanted {
                    lock = None;
                }
            }
        });
        Self { reasons: Mutex::new(Reasons::default()), sender }
    }

    /// Claude Code started (`true`) or stopped (`false`) working in every terminal.
    pub fn set_working(&self, working: bool) {
        self.update(|reasons| reasons.working = working);
    }

    /// The window of Avalon gained (`true`) or lost (`false`) the focus.
    pub fn set_focused(&self, focused: bool) {
        self.update(|reasons| reasons.focused = focused);
    }

    /// Changes a reason and takes or releases the lock. Repeating a value does nothing.
    fn update(&self, change: impl FnOnce(&mut Reasons)) {
        let mut reasons = self.reasons.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        change(&mut reasons);
        let _ = self.sender.send(reasons.working || reasons.focused);
    }
}
