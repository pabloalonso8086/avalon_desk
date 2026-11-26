//! Watches the folder of the file explorer so it refreshes when files or folders are
//! created, deleted or renamed (also from outside the app).
//!
//! Each watch covers a whole repo folder, recursively. Changes are grouped (they usually
//! come in bursts: a build, a `git checkout`…) and sent to the frontend through a channel
//! as the list of folders whose contents changed. Content edits are ignored: they do not
//! change the listing. Changes inside hidden entries (`.git`) are ignored too.

use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

use notify::event::ModifyKind;
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use serde::Serialize;
use tauri::ipc::Channel;

use crate::explorer::HIDDEN_NAMES;

/// The folder to watch does not exist.
pub const ERROR_NO_FOLDER: &str = "explorer_no_folder";

/// A burst of changes ends after this time without new ones.
const QUIET: Duration = Duration::from_millis(150);
/// A long burst is still reported at least this often.
const MAX_WAIT: Duration = Duration::from_secs(1);

/// Folders whose direct contents changed, as full paths.
#[derive(Debug, Clone, Serialize)]
pub struct ExplorerChange {
    pub dirs: Vec<String>,
}

/// Active watches, by id. Dropping a watcher stops it and ends its forwarding thread.
#[derive(Default)]
pub struct ExplorerWatchers {
    next_id: AtomicU32,
    watchers: Mutex<HashMap<u32, RecommendedWatcher>>,
}

impl ExplorerWatchers {
    fn lock(&self) -> MutexGuard<'_, HashMap<u32, RecommendedWatcher>> {
        self.watchers.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Starts watching `root` recursively. Returns the id of the watch.
    pub fn watch(&self, root: &Path, events: Channel<ExplorerChange>) -> Result<u32, String> {
        if !root.is_dir() {
            return Err(ERROR_NO_FOLDER.to_string());
        }
        let (sender, receiver) = mpsc::channel();
        let mut watcher = notify::recommended_watcher(sender).map_err(|error| error.to_string())?;
        watcher.watch(root, RecursiveMode::Recursive).map_err(|error| error.to_string())?;

        let root = root.to_path_buf();
        thread::spawn(move || forward(&root, receiver, &events));

        let id = self.next_id.fetch_add(1, Ordering::Relaxed) + 1;
        self.lock().insert(id, watcher);
        Ok(id)
    }

    /// Stops a watch. Unknown ids are ignored.
    pub fn unwatch(&self, id: u32) {
        self.lock().remove(&id);
    }
}

/// Groups the events of each burst and sends the changed folders. Ends when the watcher
/// is dropped or the frontend no longer listens.
fn forward(root: &Path, receiver: Receiver<notify::Result<Event>>, events: &Channel<ExplorerChange>) {
    while let Ok(first) = receiver.recv() {
        let mut dirs = BTreeSet::new();
        collect_changed_dirs(root, first, &mut dirs);
        let start = Instant::now();
        while start.elapsed() < MAX_WAIT {
            match receiver.recv_timeout(QUIET) {
                Ok(event) => collect_changed_dirs(root, event, &mut dirs),
                Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => break,
            }
        }
        if dirs.is_empty() {
            continue;
        }
        let change = ExplorerChange { dirs: dirs.into_iter().collect() };
        if events.send(change).is_err() {
            break;
        }
    }
}

/// Adds the parent folder of each entry created, deleted or renamed by `event`.
fn collect_changed_dirs(root: &Path, event: notify::Result<Event>, dirs: &mut BTreeSet<String>) {
    let Ok(event) = event else { return };
    let changes_listing = matches!(
        event.kind,
        EventKind::Create(_) | EventKind::Remove(_) | EventKind::Modify(ModifyKind::Name(_)) | EventKind::Any
    );
    if !changes_listing {
        return;
    }
    for path in event.paths {
        if is_hidden(root, &path) {
            continue;
        }
        if let Some(parent) = path.parent() {
            dirs.insert(parent.to_string_lossy().into_owned());
        }
    }
}

/// Whether the path is, or is inside, an entry the explorer never lists.
fn is_hidden(root: &Path, path: &Path) -> bool {
    path.strip_prefix(root)
        .unwrap_or(path)
        .components()
        .any(|component| component.as_os_str().to_str().is_some_and(|name| HIDDEN_NAMES.contains(&name)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use notify::event::{CreateKind, DataChange, RemoveKind, RenameMode};

    fn event(kind: EventKind, paths: &[&Path]) -> notify::Result<Event> {
        Ok(paths.iter().fold(Event::new(kind), |event, path| event.add_path(path.to_path_buf())))
    }

    fn changed(root: &Path, events: Vec<notify::Result<Event>>) -> Vec<String> {
        let mut dirs = BTreeSet::new();
        for event in events {
            collect_changed_dirs(root, event, &mut dirs);
        }
        dirs.into_iter().collect()
    }

    #[test]
    fn reports_parent_folders_of_created_removed_and_renamed_entries() {
        let root = Path::new("repo");
        let src = root.join("src");
        let dirs = changed(
            root,
            vec![
                event(EventKind::Create(CreateKind::File), &[&src.join("main.rs")]),
                event(EventKind::Remove(RemoveKind::Folder), &[&root.join("old")]),
                event(
                    EventKind::Modify(ModifyKind::Name(RenameMode::Both)),
                    &[&src.join("a.rs"), &root.join("b.rs")],
                ),
            ],
        );
        assert_eq!(dirs, vec![root.to_string_lossy().into_owned(), src.to_string_lossy().into_owned()]);
    }

    #[test]
    fn ignores_content_edits_and_hidden_entries() {
        let root = Path::new("repo");
        let dirs = changed(
            root,
            vec![
                event(EventKind::Modify(ModifyKind::Data(DataChange::Content)), &[&root.join("readme.md")]),
                event(EventKind::Create(CreateKind::File), &[&root.join(".git").join("index.lock")]),
                event(EventKind::Create(CreateKind::Folder), &[&root.join(".git")]),
            ],
        );
        assert!(dirs.is_empty());
    }
}
