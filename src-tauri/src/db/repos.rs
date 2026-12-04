//! Data access for the `repos` table and the workspace of each project.
//!
//! Every repo has a primary project (`repos.project_id`): the one it was created from,
//! where the macros imported from GitHub go. Other projects can use it too
//! (`project_repos`), so a repo can be in the workspace of several projects. `path` is
//! the folder of its local git clone; `role` and `description` tell what it is.

use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;

/// Error returned when creating a repo whose URL is already registered.
pub const ERROR_URL_EXISTS: &str = "repo_url_exists";
/// Error returned when adding a repo to a project that already has it.
pub const ERROR_ALREADY_IN_PROJECT: &str = "repo_already_in_project";
/// Error returned when removing a repo from its primary project.
pub const ERROR_PRIMARY_PROJECT: &str = "repo_primary_project";
/// Error returned when removing a repo that macros of the project still use.
pub const ERROR_IN_USE: &str = "repo_in_use";
/// Error returned when the role is not one of `ROLES`.
pub const ERROR_UNKNOWN_ROLE: &str = "repo_unknown_role";

/// What a repo can be in a workspace. The UI translates them.
pub const ROLES: &[&str] = &["frontend", "api", "docs", "architecture", "ui-lib", "tests", "other"];

const COLUMNS: &str = "id, url, path, github_account_id, project_id, role, description";

#[derive(Debug, Serialize)]
pub struct Repo {
    pub id: i64,
    pub url: String,
    pub path: Option<String>,
    /// GitHub account chosen for this repo. `None`: the owner rule or the default account.
    pub github_account_id: Option<i64>,
    /// Primary project: the one the repo was created from.
    pub project_id: i64,
    /// One of `ROLES`. `None`: not given.
    pub role: Option<String>,
    /// What to look for in the repo, written by the user. `None`: not given.
    pub description: Option<String>,
}

fn from_row(row: &rusqlite::Row) -> rusqlite::Result<Repo> {
    Ok(Repo {
        id: row.get(0)?,
        url: row.get(1)?,
        path: row.get(2)?,
        github_account_id: row.get(3)?,
        project_id: row.get(4)?,
        role: row.get(5)?,
        description: row.get(6)?,
    })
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

/// Errors of the workspace changes (`link`, `unlink`, `update_details`).
#[derive(Debug)]
pub enum WorkspaceError {
    AlreadyInProject,
    PrimaryProject,
    InUse,
    UnknownRole,
    Db(rusqlite::Error),
}

impl From<rusqlite::Error> for WorkspaceError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Db(error)
    }
}

impl std::fmt::Display for WorkspaceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AlreadyInProject => f.write_str(ERROR_ALREADY_IN_PROJECT),
            Self::PrimaryProject => f.write_str(ERROR_PRIMARY_PROJECT),
            Self::InUse => f.write_str(ERROR_IN_USE),
            Self::UnknownRole => f.write_str(ERROR_UNKNOWN_ROLE),
            Self::Db(error) => error.fmt(f),
        }
    }
}

/// Repos of a project (its own and the ones of other projects it uses), alphabetically by URL.
pub fn list(conn: &Connection, project_id: i64) -> rusqlite::Result<Vec<Repo>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM repos
         WHERE project_id = ?1 OR id IN (SELECT repo_id FROM project_repos WHERE project_id = ?1)
         ORDER BY url COLLATE NOCASE"
    ))?;
    let rows = stmt.query_map([project_id], from_row)?;
    rows.collect()
}

/// A repo that a project can add to its workspace, with the name of its primary project.
#[derive(Debug, Serialize)]
pub struct LinkableRepo {
    pub id: i64,
    pub url: String,
    pub project_name: String,
}

/// Repos of other projects that the project does not use yet, alphabetically by URL.
pub fn list_linkable(conn: &Connection, project_id: i64) -> rusqlite::Result<Vec<LinkableRepo>> {
    let mut stmt = conn.prepare(
        "SELECT r.id, r.url, p.name FROM repos r JOIN projects p ON p.id = r.project_id
         WHERE r.project_id <> ?1
           AND r.id NOT IN (SELECT repo_id FROM project_repos WHERE project_id = ?1)
         ORDER BY r.url COLLATE NOCASE",
    )?;
    let rows = stmt.query_map([project_id], |row| {
        Ok(LinkableRepo { id: row.get(0)?, url: row.get(1)?, project_name: row.get(2)? })
    })?;
    rows.collect()
}

/// Creates a repo of a project, its primary project. The URL is unique across all projects.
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
        project_id,
        role: None,
        description: None,
    })
}

/// Whether the project can use the repo: it is its primary project or it was added to it.
pub fn belongs_to(conn: &Connection, repo_id: i64, project_id: i64) -> rusqlite::Result<bool> {
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM repos WHERE id = ?1 AND project_id = ?2)
             OR EXISTS(SELECT 1 FROM project_repos WHERE repo_id = ?1 AND project_id = ?2)",
        [repo_id, project_id],
        |row| row.get(0),
    )
}

/// Adds an existing repo (of another project) to the workspace of a project.
pub fn link(conn: &Connection, project_id: i64, repo_id: i64) -> Result<(), WorkspaceError> {
    if belongs_to(conn, repo_id, project_id)? {
        return Err(WorkspaceError::AlreadyInProject);
    }
    conn.execute("INSERT INTO project_repos (project_id, repo_id) VALUES (?1, ?2)", [project_id, repo_id])?;
    Ok(())
}

/// Removes a repo added to a project. Its primary project cannot remove it, and neither
/// can a project with macros that use it.
pub fn unlink(conn: &Connection, project_id: i64, repo_id: i64) -> Result<(), WorkspaceError> {
    let primary: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM repos WHERE id = ?1 AND project_id = ?2)",
        [repo_id, project_id],
        |row| row.get(0),
    )?;
    if primary {
        return Err(WorkspaceError::PrimaryProject);
    }
    let in_use: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM macros m LEFT JOIN epics e ON e.id = m.epic_id
                       WHERE m.repo_id = ?1 AND COALESCE(m.project_id, e.project_id) = ?2)",
        [repo_id, project_id],
        |row| row.get(0),
    )?;
    if in_use {
        return Err(WorkspaceError::InUse);
    }
    conn.execute("DELETE FROM project_repos WHERE project_id = ?1 AND repo_id = ?2", [project_id, repo_id])?;
    Ok(())
}

/// Changes the role and the description of a repo. Blank texts are stored as null.
pub fn update_details(
    conn: &Connection,
    id: i64,
    role: Option<&str>,
    description: Option<&str>,
) -> Result<(), WorkspaceError> {
    let role = role.map(str::trim).filter(|role| !role.is_empty());
    if role.is_some_and(|role| !ROLES.contains(&role)) {
        return Err(WorkspaceError::UnknownRole);
    }
    let description = description.map(str::trim).filter(|text| !text.is_empty());
    conn.execute(
        "UPDATE repos SET role = ?1, description = ?2 WHERE id = ?3",
        rusqlite::params![role, description, id],
    )?;
    Ok(())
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

    #[test]
    fn a_linked_repo_is_listed_in_both_projects() {
        let conn = open_in_memory();
        let a = insert_project(&conn, "a");
        let b = insert_project(&conn, "b");
        let repo = create(&conn, a, "https://example.com/a.git", None).unwrap();
        link(&conn, b, repo.id).unwrap();

        let listed = list(&conn, b).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].project_id, a);
        assert!(belongs_to(&conn, repo.id, b).unwrap());
        assert!(matches!(link(&conn, b, repo.id), Err(WorkspaceError::AlreadyInProject)));
        assert!(matches!(link(&conn, a, repo.id), Err(WorkspaceError::AlreadyInProject)));
    }

    #[test]
    fn the_primary_project_is_never_linked() {
        let conn = open_in_memory();
        let a = insert_project(&conn, "a");
        let repo = create(&conn, a, "https://example.com/a.git", None).unwrap();
        assert!(conn
            .execute("INSERT INTO project_repos (project_id, repo_id) VALUES (?1, ?2)", [a, repo.id])
            .is_err());
    }

    #[test]
    fn unlinks_only_unused_repos_of_other_projects() {
        let conn = open_in_memory();
        let a = insert_project(&conn, "a");
        let b = insert_project(&conn, "b");
        let repo = create(&conn, a, "https://example.com/a.git", None).unwrap();
        link(&conn, b, repo.id).unwrap();
        assert!(matches!(unlink(&conn, a, repo.id), Err(WorkspaceError::PrimaryProject)));

        conn.execute(
            "INSERT INTO macros (name, slug, status_id, created_at, updated_at, project_id, repo_id)
             VALUES ('m', 'm', (SELECT id FROM statuses WHERE name = 'Triage'), 0, 0, ?1, ?2)",
            [b, repo.id],
        )
        .unwrap();
        assert!(matches!(unlink(&conn, b, repo.id), Err(WorkspaceError::InUse)));

        conn.execute("DELETE FROM macros", []).unwrap();
        unlink(&conn, b, repo.id).unwrap();
        assert!(!belongs_to(&conn, repo.id, b).unwrap());
    }

    #[test]
    fn lists_only_repos_the_project_can_add() {
        let conn = open_in_memory();
        let a = insert_project(&conn, "a");
        let b = insert_project(&conn, "b");
        let own = create(&conn, a, "https://example.com/own.git", None).unwrap();
        let other = create(&conn, b, "https://example.com/other.git", None).unwrap();
        let linked = create(&conn, b, "https://example.com/linked.git", None).unwrap();
        link(&conn, a, linked.id).unwrap();

        let linkable = list_linkable(&conn, a).unwrap();
        assert_eq!(linkable.iter().map(|repo| repo.id).collect::<Vec<_>>(), vec![other.id]);
        assert_eq!(linkable[0].project_name, "b");
        assert!(list_linkable(&conn, b).unwrap().iter().any(|repo| repo.id == own.id));
    }

    #[test]
    fn updates_role_and_description() {
        let conn = open_in_memory();
        let project = insert_project(&conn, "p");
        let repo = create(&conn, project, "https://example.com/a.git", None).unwrap();
        update_details(&conn, repo.id, Some("api"), Some("  REST API  ")).unwrap();
        let listed = &list(&conn, project).unwrap()[0];
        assert_eq!(listed.role.as_deref(), Some("api"));
        assert_eq!(listed.description.as_deref(), Some("REST API"));

        assert!(matches!(update_details(&conn, repo.id, Some("cook"), None), Err(WorkspaceError::UnknownRole)));
        update_details(&conn, repo.id, Some(" "), Some("")).unwrap();
        let listed = &list(&conn, project).unwrap()[0];
        assert_eq!((listed.role.as_deref(), listed.description.as_deref()), (None, None));
    }
}
