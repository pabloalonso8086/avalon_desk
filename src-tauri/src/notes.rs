//! Notes of the items: one Markdown file per item in the notes folder, named
//! `<item_type>_<id>.md` (e.g. `macro_7.md`). It is created, empty, the first time it is
//! opened. The name uses the `id`, so renaming the item keeps its notes.

use std::fs::{self, OpenOptions};
use std::io;
use std::path::PathBuf;

use crate::db::item_ref::{ItemKind, ItemRef};

/// Notes folder (`notes/` next to the executable).
pub struct Notes {
    dir: PathBuf,
}

impl Notes {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    fn path(&self, item: ItemRef) -> PathBuf {
        self.dir.join(file_name(item))
    }

    /// Content of the item's notes. Creates the empty file (and the folder) if missing.
    pub fn open(&self, item: ItemRef) -> io::Result<String> {
        let path = self.path(item);
        if !path.exists() {
            fs::create_dir_all(&self.dir)?;
            // `create_new`: never truncates a file created in the meantime.
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(_) => {}
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
        }
        fs::read_to_string(path)
    }

    /// Absolute path of the item's notes file. Creates the empty file if missing, so it
    /// can be handed to another program (e.g. to Faro as specs).
    pub fn existing_path(&self, item: ItemRef) -> io::Result<PathBuf> {
        self.open(item)?;
        let path = self.path(item);
        Ok(fs::canonicalize(&path).map(strip_verbatim).unwrap_or(path))
    }

    /// Replaces the content of the item's notes.
    pub fn save(&self, item: ItemRef, content: &str) -> io::Result<()> {
        fs::create_dir_all(&self.dir)?;
        fs::write(self.path(item), content)
    }

    /// Appends the notes of `from` to those of `into` and deletes the file of `from`
    /// (merging two macros, `db/macro_merge.rs`). Nothing to do if `from` has none.
    pub fn merge(&self, from: ItemRef, into: ItemRef) -> io::Result<()> {
        let from_path = self.path(from);
        let Ok(extra) = fs::read_to_string(&from_path) else {
            return Ok(());
        };
        if !extra.trim().is_empty() {
            let current = fs::read_to_string(self.path(into)).unwrap_or_default();
            self.save(into, &merged(&current, &extra))?;
        }
        fs::remove_file(from_path)
    }
}

/// `current`, a blank line and `extra`; just `extra` when `current` is empty.
fn merged(current: &str, extra: &str) -> String {
    let current = current.trim_end();
    if current.is_empty() {
        extra.to_string()
    } else {
        format!("{current}\n\n{extra}")
    }
}

/// Without the `\\?\` prefix that `canonicalize` adds on Windows, which other programs
/// do not understand. Network paths (`\\?\UNC\…`) are kept as they are.
fn strip_verbatim(path: PathBuf) -> PathBuf {
    match path.to_str().and_then(|text| text.strip_prefix(r"\\?\")) {
        Some(rest) if !rest.starts_with(r"UNC\") => PathBuf::from(rest),
        _ => path,
    }
}

/// `<item_type>_<id>.md`.
pub fn file_name(item: ItemRef) -> String {
    let kind = match item.kind {
        ItemKind::Project => "project",
        ItemKind::Epic => "epic",
        ItemKind::Macro => "macro",
        ItemKind::Task => "task",
    };
    format!("{kind}_{}.md", item.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_notes(name: &str) -> Notes {
        let dir = std::env::temp_dir().join(format!("avalon_notes_{name}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        Notes::new(dir)
    }

    #[test]
    fn names_the_file_with_type_and_id() {
        assert_eq!(file_name(ItemRef::new(ItemKind::Macro, 7)), "macro_7.md");
        assert_eq!(file_name(ItemRef::new(ItemKind::Project, 12)), "project_12.md");
    }

    #[test]
    fn creates_the_file_when_opened_and_saves_it() {
        let notes = temp_notes("create");
        let item = ItemRef::new(ItemKind::Macro, 3);
        assert_eq!(notes.open(item).unwrap(), "");
        assert!(notes.path(item).exists());

        notes.save(item, "# Notes\n").unwrap();
        assert_eq!(notes.open(item).unwrap(), "# Notes\n");
        let _ = fs::remove_dir_all(&notes.dir);
    }

    #[test]
    fn merging_appends_the_notes_and_deletes_the_old_file() {
        let notes = temp_notes("merge");
        let (from, into) = (ItemRef::new(ItemKind::Macro, 1), ItemRef::new(ItemKind::Macro, 2));
        notes.save(from, "old notes\n").unwrap();
        notes.save(into, "new notes\n\n\n").unwrap();
        notes.merge(from, into).unwrap();
        assert_eq!(notes.open(into).unwrap(), "new notes\n\nold notes\n");
        assert!(!notes.path(from).exists());

        let other = ItemRef::new(ItemKind::Macro, 3);
        notes.save(from, "only\n").unwrap();
        notes.merge(from, other).unwrap();
        assert_eq!(notes.open(other).unwrap(), "only\n");
        notes.merge(from, other).unwrap();
        let _ = fs::remove_dir_all(&notes.dir);
    }

    #[test]
    fn strips_the_verbatim_prefix_but_not_on_network_paths() {
        assert_eq!(strip_verbatim(PathBuf::from(r"\\?\C:\notes\macro_1.md")), PathBuf::from(r"C:\notes\macro_1.md"));
        assert_eq!(strip_verbatim(PathBuf::from(r"\\?\UNC\server\notes")), PathBuf::from(r"\\?\UNC\server\notes"));
        assert_eq!(strip_verbatim(PathBuf::from("/tmp/notes")), PathBuf::from("/tmp/notes"));
    }
}
