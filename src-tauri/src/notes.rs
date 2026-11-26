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

    /// Replaces the content of the item's notes.
    pub fn save(&self, item: ItemRef, content: &str) -> io::Result<()> {
        fs::create_dir_all(&self.dir)?;
        fs::write(self.path(item), content)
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
}
