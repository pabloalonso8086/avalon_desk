//! File explorer of the project view: lists one folder level at a time.

use std::fs;
use std::io;
use std::path::Path;

use serde::Serialize;

/// Entries that are never listed (as VS Code does by default).
pub(crate) const HIDDEN_NAMES: &[&str] = &[".git"];

#[derive(Debug, Serialize, PartialEq)]
pub struct DirEntry {
    pub name: String,
    /// Full path, used to list the folder when it is expanded.
    pub path: String,
    pub is_dir: bool,
}

/// Direct children of `path`: folders first, then files, each group sorted by name
/// ignoring case. Entries that cannot be read are skipped.
pub fn list_dir(path: &Path) -> io::Result<Vec<DirEntry>> {
    let mut entries: Vec<DirEntry> = fs::read_dir(path)?
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            if HIDDEN_NAMES.contains(&name.as_str()) {
                return None;
            }
            let full = entry.path();
            Some(DirEntry {
                name,
                // `is_dir` follows links, so a link to a folder can be expanded.
                is_dir: full.is_dir(),
                path: full.to_string_lossy().into_owned(),
            })
        })
        .collect();
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("avalon-explorer-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn lists_folders_first_sorted_by_name_and_hides_git() {
        let dir = temp_dir("sort");
        fs::create_dir(dir.join("src")).unwrap();
        fs::create_dir(dir.join("Assets")).unwrap();
        fs::create_dir(dir.join(".git")).unwrap();
        fs::write(dir.join("readme.md"), "").unwrap();
        fs::write(dir.join("Cargo.toml"), "").unwrap();

        let names: Vec<(String, bool)> =
            list_dir(&dir).unwrap().into_iter().map(|entry| (entry.name, entry.is_dir)).collect();
        assert_eq!(
            names,
            vec![
                ("Assets".to_string(), true),
                ("src".to_string(), true),
                ("Cargo.toml".to_string(), false),
                ("readme.md".to_string(), false),
            ]
        );
    }

    #[test]
    fn missing_folder_is_an_error() {
        let dir = temp_dir("missing").join("does-not-exist");
        assert!(list_dir(&dir).is_err());
    }
}
