//! Data access for the `repos` table.
//!
//! Every repo belongs to exactly one project (`repos.project_id`): it is created from that
//! project and never shared. `path` is the folder of its local git clone.

use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;

/// Error returned when creating a repo whose URL is already registered.
pub const ERROR_URL_EXISTS: &str = "repo_url_exists";

#[derive(Debug, Serialize)]
pub struct Repo {
    pub id: i64,
    pub url: String,
    pub path: Option<String>,
    /// GitHub account chosen for this repo. `None`: the owner rule or the default account.
    pub github_account_id: Option<i64>,
}

#[derive(Debug)]
pub enum CreateError {
    UrlExists,
    Db(rusqlite::Error),
}

impl From<rusqlite::Error> for CreateError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Db(error)
    }
}

impl std::fmt::Display for CreateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UrlExists => f.write_str(ERROR_URL_EXISTS),
            Self::Db(error) => error.fmt(f),
        }
    }
}

/// Repos of a project, alphabetically by URL.
pub fn list(conn: &Connection, project_id: i64) -> rusqlite::Result<Vec<Repo>> {
    let mut stmt =
        conn.prepare("SELECT id, url, path, github_account_id FROM repos WHERE project_id = ?1 ORDER BY url COLLATE NOCASE")?;
    let rows = stmt.query_map([project_id], |row| {
        Ok(Repo {
            id: row.get(0)?,
            url: row.get(1)?,
            path: row.get(2)?,
            github_account_id: row.get(3)?,
        })
    })?;
    rows.collect()
}

/// Creates a repo of a project. The URL is unique across all projects.
pub fn create(conn: &Connection, project_id: i64, url: &str, path: Option<&str>) -> Result<Repo, CreateError> {
    let existing: Option<i64> = conn
        .query_row("SELECT id FROM repos WHERE url = ?1", [url], |row| row.get(0))
        .optional()?;
    if existing.is_some() {
        return Err(CreateError::UrlExists);
    }

    conn.execute(
        "INSERT INTO repos (url, path, project_id) VALUES (?1, ?2, ?3)",
        rusqlite::params![url, path, project_id],
    )?;
    Ok(Repo {
        id: conn.last_insert_rowid(),
        url: url.to_string(),
        path: path.map(str::to_string),
        github_account_id: None,
    })
}

/// Whether the repo belongs to the project.
pub fn belongs_to(conn: &Connection, repo_id: i64, project_id: i64) -> rusqlite::Result<bool> {
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM repos WHERE id = ?1 AND project_id = ?2)",
        [repo_id, project_id],
        |row| row.get(0),
    )
}

/// Changes the local path of a repo.
pub fn update_path(conn: &Connection, id: i64, path: Option<&str>) -> rusqlite::Result<()> {
    conn.execute("UPDATE repos SET path = ?1 WHERE id = ?2", rusqlite::params![path, id])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    fn insert_project(conn: &Connection, slug: &str) -> i64 {
        conn.execute(
            "INSERT INTO projects (name, slug, status_id, created_at, updated_at)
             VALUES (?1, ?1, (SELECT id FROM statuses WHERE name = 'Triage'), 0, 0)",
            [slug],
        )
        .unwrap();
        conn.last_insert_rowid()
    }

    #[test]
    fn rejects_duplicated_url_even_in_another_project() {
        let conn = open_in_memory();
        let a = insert_project(&conn, "a");
        let b = insert_project(&conn, "b");
        create(&conn, a, "https://example.com/a.git", None).unwrap();
        assert!(matches!(
            create(&conn, b, "https://example.com/a.git", None),
            Err(CreateError::UrlExists)
        ));
    }

    #[test]
    fn lists_only_the_repos_of_the_project() {
        let conn = open_in_memory();
        let a = insert_project(&conn, "a");
        let b = insert_project(&conn, "b");
        let repo = create(&conn, a, "https://example.com/a.git", None).unwrap();
        create(&conn, b, "https://example.com/b.git", None).unwrap();

        let listed: Vec<i64> = list(&conn, a).unwrap().into_iter().map(|r| r.id).collect();
        assert_eq!(listed, vec![repo.id]);
        assert!(belongs_to(&conn, repo.id, a).unwrap());
        assert!(!belongs_to(&conn, repo.id, b).unwrap());
    }

    #[test]
    fn a_repo_cannot_exist_without_project() {
        let conn = open_in_memory();
        assert!(conn.execute("INSERT INTO repos (url) VALUES ('https://example.com/a.git')", []).is_err());
    }

    #[test]
    fn updates_path() {
        let conn = open_in_memory();
        let project = insert_project(&conn, "p");
        let repo = create(&conn, project, "https://example.com/a.git", None).unwrap();
        update_path(&conn, repo.id, Some("C:/code/a")).unwrap();
        assert_eq!(list(&conn, project).unwrap()[0].path.as_deref(), Some("C:/code/a"));
    }
}
