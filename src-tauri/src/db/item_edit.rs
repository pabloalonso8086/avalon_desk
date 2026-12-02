//! Create and edit epics, macros and tasks (item popup of the ToDo view).
//! Projects are edited in Settings (`projects.rs`). Items are never deleted, except a macro merged into
//! another one (`macro_merge.rs`).

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

use super::item_ref::{ItemKind, ItemRef};
use super::propagation;
use super::repos;
use super::slug::unique_slug_excluding;
use super::statuses;

pub const ERROR_NAME_REQUIRED: &str = "item_name_required";
/// The item cannot hang from that parent (e.g. a task directly under a project).
pub const ERROR_INVALID_PARENT: &str = "item_invalid_parent";
/// Projects are not edited here.
pub const ERROR_NOT_EDITABLE: &str = "item_not_editable";
/// A macro with a branch always has a repo.
pub const ERROR_BRANCH_REQUIRES_REPO: &str = "macro_branch_requires_repo";
/// Macros can only use repos of their own project.
pub const ERROR_REPO_NOT_IN_PROJECT: &str = "item_repo_not_in_project";
/// A macro can only be moved to an epic of its own project.
pub const ERROR_MOVE_OTHER_PROJECT: &str = "item_move_other_project";
/// A task that comes from a GitHub issue can only move to a macro of the same repo.
pub const ERROR_MOVE_OTHER_REPO: &str = "item_move_other_repo";

/// Full epic, macro or task, for the item popup.
#[derive(Debug, Serialize)]
pub struct ItemDetail {
    pub kind: ItemKind,
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub status_id: i64,
    pub created_at: i64,
    pub updated_at: i64,
    pub closed_at: Option<i64>,
    pub deadline: Option<i64>,
    /// Macros only. Epics group macros of several repos; tasks use their macro's.
    pub repo_id: Option<i64>,
    /// Macros only.
    pub branch: Option<String>,
    /// Macros only.
    pub issue: Option<String>,
    /// Project the item belongs to, directly or through its parents.
    pub project_id: i64,
    /// Macros only: their epic (null when they hang directly from the project).
    pub epic_id: Option<i64>,
    /// Macros only: name of that epic.
    pub epic_name: Option<String>,
    /// Whether it has lower items. Changing its status then asks for confirmation.
    pub has_children: bool,
}

/// Data sent by the item popup. Fields that the kind does not have are ignored.
#[derive(Debug, Clone, Deserialize)]
pub struct ItemInput {
    pub name: String,
    /// Empty: generated from the name. Otherwise it is slugified and made unique.
    #[serde(default)]
    pub slug: String,
    /// `None`: the default status (Triage) on create, the current one on update.
    pub status_id: Option<i64>,
    pub deadline: Option<i64>,
    #[serde(default)]
    pub repo_id: Option<i64>,
    #[serde(default)]
    pub branch: Option<String>,
    #[serde(default)]
    pub issue: Option<String>,
}

#[derive(Debug)]
pub enum ItemError {
    NameRequired,
    InvalidParent,
    NotEditable,
    BranchRequiresRepo,
    RepoNotInProject,
    MoveOtherProject,
    MoveOtherRepo,
    Db(rusqlite::Error),
}

impl From<rusqlite::Error> for ItemError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Db(error)
    }
}

impl std::fmt::Display for ItemError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NameRequired => f.write_str(ERROR_NAME_REQUIRED),
            Self::InvalidParent => f.write_str(ERROR_INVALID_PARENT),
            Self::NotEditable => f.write_str(ERROR_NOT_EDITABLE),
            Self::BranchRequiresRepo => f.write_str(ERROR_BRANCH_REQUIRES_REPO),
            Self::RepoNotInProject => f.write_str(ERROR_REPO_NOT_IN_PROJECT),
            Self::MoveOtherProject => f.write_str(ERROR_MOVE_OTHER_PROJECT),
            Self::MoveOtherRepo => f.write_str(ERROR_MOVE_OTHER_REPO),
            Self::Db(error) => error.fmt(f),
        }
    }
}

/// Fields that only some kinds have, already cleaned for the kind.
struct ExtraFields {
    repo_id: Option<i64>,
    branch: Option<String>,
    issue: Option<String>,
}

pub fn get(conn: &Connection, item: ItemRef) -> Result<ItemDetail, ItemError> {
    let sql = match item.kind {
        ItemKind::Epic => {
            "SELECT id, name, slug, status_id, created_at, updated_at, closed_at, deadline,
                    NULL, NULL, NULL, project_id, NULL, NULL
             FROM epics WHERE id = ?1"
        }
        ItemKind::Macro => {
            "SELECT m.id, m.name, m.slug, m.status_id, m.created_at, m.updated_at, m.closed_at, m.deadline,
                    m.repo_id, m.branch, m.issue, COALESCE(m.project_id, e.project_id), m.epic_id, e.name
             FROM macros m
             LEFT JOIN epics e ON e.id = m.epic_id
             WHERE m.id = ?1"
        }
        ItemKind::Task => {
            "SELECT t.id, t.name, t.slug, t.status_id, t.created_at, t.updated_at, t.closed_at, t.deadline,
                    NULL, NULL, NULL, COALESCE(m.project_id, e.project_id), NULL, NULL
             FROM tasks t
             JOIN macros m ON m.id = t.macro_id
             LEFT JOIN epics e ON e.id = m.epic_id
             WHERE t.id = ?1"
        }
        ItemKind::Project => return Err(ItemError::NotEditable),
    };
    let mut detail = conn.query_row(sql, [item.id], |row| {
        Ok(ItemDetail {
            kind: item.kind,
            id: row.get(0)?,
            name: row.get(1)?,
            slug: row.get(2)?,
            status_id: row.get(3)?,
            created_at: row.get(4)?,
            updated_at: row.get(5)?,
            closed_at: row.get(6)?,
            deadline: row.get(7)?,
            repo_id: row.get(8)?,
            branch: row.get(9)?,
            issue: row.get(10)?,
            project_id: row.get(11)?,
            epic_id: row.get(12)?,
            epic_name: row.get(13)?,
            has_children: false,
        })
    })?;
    detail.has_children = propagation::has_children(conn, item)?;
    Ok(detail)
}

/// Creates an epic (in a project), a macro (in a project or an epic) or a task (in a
/// macro). Its status propagates up, so a new item can reopen its parents.
pub fn create(conn: &Connection, kind: ItemKind, parent: ItemRef, input: &ItemInput) -> Result<ItemDetail, ItemError> {
    let tx = conn.unchecked_transaction()?;
    let item = insert(&tx, kind, parent, input)?;
    tx.commit()?;
    get(conn, item)
}

/// Same as `create`, inside the caller's transaction. Returns the new item.
pub(crate) fn insert(tx: &Connection, kind: ItemKind, parent: ItemRef, input: &ItemInput) -> Result<ItemRef, ItemError> {
    let valid_parent = matches!(
        (kind, parent.kind),
        (ItemKind::Epic, ItemKind::Project)
            | (ItemKind::Macro, ItemKind::Project | ItemKind::Epic)
            | (ItemKind::Task, ItemKind::Macro)
    );
    if !valid_parent {
        return Err(ItemError::InvalidParent);
    }
    let name = required_name(input)?;
    let extra = extra_fields(kind, input)?;
    check_repo(tx, extra.repo_id, project_id_of(tx, parent)?)?;

    let slug = resolve_slug(&tx, kind, input, name, None)?;
    let status_id = match input.status_id {
        Some(id) => id,
        None => statuses::id_by_name(&tx, statuses::DEFAULT_STATUS)?,
    };
    let now = super::now();
    let closed_at = if statuses::is_closing(&tx, status_id)? { Some(now) } else { None };

    match kind {
        ItemKind::Epic => tx.execute(
            "INSERT INTO epics (name, slug, status_id, created_at, updated_at, closed_at, deadline, project_id)
             VALUES (?1, ?2, ?3, ?4, ?4, ?5, ?6, ?7)",
            params![name, slug, status_id, now, closed_at, input.deadline, parent.id],
        )?,
        ItemKind::Macro => {
            let (project_id, epic_id) = match parent.kind {
                ItemKind::Project => (Some(parent.id), None),
                _ => (None, Some(parent.id)),
            };
            tx.execute(
                "INSERT INTO macros (name, slug, status_id, created_at, updated_at, closed_at, deadline,
                                     project_id, epic_id, branch, issue, repo_id)
                 VALUES (?1, ?2, ?3, ?4, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    name,
                    slug,
                    status_id,
                    now,
                    closed_at,
                    input.deadline,
                    project_id,
                    epic_id,
                    extra.branch,
                    extra.issue,
                    extra.repo_id
                ],
            )?
        }
        ItemKind::Task => tx.execute(
            "INSERT INTO tasks (name, slug, status_id, created_at, updated_at, closed_at, deadline, macro_id)
             VALUES (?1, ?2, ?3, ?4, ?4, ?5, ?6, ?7)",
            params![name, slug, status_id, now, closed_at, input.deadline, parent.id],
        )?,
        ItemKind::Project => return Err(ItemError::InvalidParent),
    };
    let item = ItemRef::new(kind, tx.last_insert_rowid());
    propagation::propagate_up(tx, item)?;
    Ok(item)
}

/// Updates an epic, macro or task. A new status propagates down (the popup asks for
/// confirmation first when the item has lower items) and up.
pub fn update(conn: &Connection, item: ItemRef, input: &ItemInput) -> Result<ItemDetail, ItemError> {
    if item.kind == ItemKind::Project {
        return Err(ItemError::NotEditable);
    }
    let name = required_name(input)?;
    let extra = extra_fields(item.kind, input)?;
    let tx = conn.unchecked_transaction()?;
    check_repo(&tx, extra.repo_id, project_id_of(&tx, item)?)?;

    let current_status = propagation::status_of(&tx, item)?;
    let slug = resolve_slug(&tx, item.kind, input, name, Some(item.id))?;
    tx.execute(
        &format!(
            "UPDATE {} SET name = ?1, slug = ?2, deadline = ?3, updated_at = ?4 WHERE id = ?5",
            item.kind.table()
        ),
        params![name, slug, input.deadline, super::now(), item.id],
    )?;
    if item.kind == ItemKind::Macro {
        tx.execute(
            "UPDATE macros SET repo_id = ?1, branch = ?2, issue = ?3 WHERE id = ?4",
            params![extra.repo_id, extra.branch, extra.issue, item.id],
        )?;
    }
    if let Some(status_id) = input.status_id {
        if status_id != current_status {
            propagation::change_status(&tx, item, status_id)?;
        }
    }
    tx.commit()?;

    get(conn, item)
}

/// Project of any item (itself for a project).
fn project_id_of(conn: &Connection, item: ItemRef) -> Result<i64, ItemError> {
    match item.kind {
        ItemKind::Project => Ok(item.id),
        _ => Ok(get(conn, item)?.project_id),
    }
}

/// An item can only use a repo of its own project.
fn check_repo(conn: &Connection, repo_id: Option<i64>, project_id: i64) -> Result<(), ItemError> {
    match repo_id {
        Some(repo_id) if !repos::belongs_to(conn, repo_id, project_id)? => Err(ItemError::RepoNotInProject),
        _ => Ok(()),
    }
}

fn required_name(input: &ItemInput) -> Result<&str, ItemError> {
    let name = input.name.trim();
    if name.is_empty() {
        Err(ItemError::NameRequired)
    } else {
        Ok(name)
    }
}

fn resolve_slug(
    conn: &Connection,
    kind: ItemKind,
    input: &ItemInput,
    name: &str,
    id: Option<i64>,
) -> rusqlite::Result<String> {
    let source = match input.slug.trim() {
        "" => name,
        slug => slug,
    };
    unique_slug_excluding(conn, kind.slug_table(), source, id)
}

/// Trims the text and turns an empty one into `None`.
fn clean_text(value: &Option<String>) -> Option<String> {
    value.as_deref().map(str::trim).filter(|v| !v.is_empty()).map(str::to_string)
}

fn extra_fields(kind: ItemKind, input: &ItemInput) -> Result<ExtraFields, ItemError> {
    match kind {
        ItemKind::Macro => {
            let branch = clean_text(&input.branch);
            if branch.is_some() && input.repo_id.is_none() {
                return Err(ItemError::BranchRequiresRepo);
            }
            Ok(ExtraFields {
                repo_id: input.repo_id,
                branch,
                issue: clean_text(&input.issue),
            })
        }
        _ => Ok(ExtraFields {
            repo_id: None,
            branch: None,
            issue: None,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::db::projects::{self, ProjectInput};

    fn input(name: &str) -> ItemInput {
        ItemInput {
            name: name.to_string(),
            slug: String::new(),
            status_id: None,
            deadline: None,
            repo_id: None,
            branch: None,
            issue: None,
        }
    }

    fn project(conn: &Connection) -> ItemRef {
        named_project(conn, "Project")
    }

    fn named_project(conn: &Connection, name: &str) -> ItemRef {
        let input = ProjectInput {
            name: name.to_string(),
            slug: String::new(),
            status_id: None,
            deadline: None,
        };
        ItemRef::new(ItemKind::Project, projects::create(conn, &input).unwrap().id)
    }

    fn reference(detail: &ItemDetail) -> ItemRef {
        ItemRef::new(detail.kind, detail.id)
    }

    #[test]
    fn creates_items_under_their_valid_parents() {
        let conn = open_in_memory();
        let project = project(&conn);
        let triage = statuses::id_by_name(&conn, "Triage").unwrap();

        let epic = create(&conn, ItemKind::Epic, project, &input("My Epic")).unwrap();
        let in_epic = create(&conn, ItemKind::Macro, reference(&epic), &input("In epic")).unwrap();
        let direct = create(&conn, ItemKind::Macro, project, &input("Direct")).unwrap();
        let task = create(&conn, ItemKind::Task, reference(&in_epic), &input("Task")).unwrap();

        assert_eq!(epic.slug, "my-epic");
        assert_eq!(epic.status_id, triage);
        assert_eq!(in_epic.project_id, project.id);
        assert_eq!(direct.project_id, project.id);
        assert_eq!(task.project_id, project.id);
        assert!(get(&conn, reference(&epic)).unwrap().has_children);
        assert!(!task.has_children);
    }

    #[test]
    fn rejects_invalid_parents_and_projects() {
        let conn = open_in_memory();
        let project = project(&conn);
        let epic = reference(&create(&conn, ItemKind::Epic, project, &input("epic")).unwrap());

        assert!(matches!(
            create(&conn, ItemKind::Task, project, &input("task")),
            Err(ItemError::InvalidParent)
        ));
        assert!(matches!(
            create(&conn, ItemKind::Epic, epic, &input("epic 2")),
            Err(ItemError::InvalidParent)
        ));
        assert!(matches!(update(&conn, project, &input("p")), Err(ItemError::NotEditable)));
    }

    #[test]
    fn requires_a_name() {
        let conn = open_in_memory();
        let project = project(&conn);
        assert!(matches!(
            create(&conn, ItemKind::Epic, project, &input("   ")),
            Err(ItemError::NameRequired)
        ));
    }

    #[test]
    fn a_macro_branch_requires_a_repo() {
        let conn = open_in_memory();
        let project = project(&conn);
        let mut with_branch = input("macro");
        with_branch.branch = Some("feat/x".to_string());
        assert!(matches!(
            create(&conn, ItemKind::Macro, project, &with_branch),
            Err(ItemError::BranchRequiresRepo)
        ));

        let repo = repos::create(&conn, project.id, "https://example.com/a.git", None).unwrap();
        with_branch.repo_id = Some(repo.id);
        with_branch.issue = Some("  #12 ".to_string());
        let created = create(&conn, ItemKind::Macro, project, &with_branch).unwrap();
        assert_eq!(created.branch.as_deref(), Some("feat/x"));
        assert_eq!(created.issue.as_deref(), Some("#12"));
        assert_eq!(created.repo_id, Some(repo.id));
    }

    #[test]
    fn rejects_a_repo_of_another_project() {
        let conn = open_in_memory();
        let project = project(&conn);
        let other = named_project(&conn, "Other");
        let foreign = repos::create(&conn, other.id, "https://example.com/other.git", None).unwrap();
        let own = repos::create(&conn, project.id, "https://example.com/own.git", None).unwrap();

        let epic = create(&conn, ItemKind::Epic, project, &input("Epic")).unwrap();
        let mut data = input("Macro");
        data.repo_id = Some(foreign.id);
        assert!(matches!(
            create(&conn, ItemKind::Macro, reference(&epic), &data),
            Err(ItemError::RepoNotInProject)
        ));

        data.repo_id = Some(own.id);
        let created = create(&conn, ItemKind::Macro, reference(&epic), &data).unwrap();
        data.repo_id = Some(foreign.id);
        data.slug = created.slug.clone();
        assert!(matches!(
            update(&conn, reference(&created), &data),
            Err(ItemError::RepoNotInProject)
        ));
    }

    #[test]
    fn epics_have_no_repo() {
        let conn = open_in_memory();
        let project = project(&conn);
        let repo = repos::create(&conn, project.id, "https://example.com/a.git", None).unwrap();
        let mut data = input("Epic");
        data.repo_id = Some(repo.id);
        let epic = create(&conn, ItemKind::Epic, project, &data).unwrap();
        assert_eq!(epic.repo_id, None);
        data.slug = epic.slug.clone();
        assert_eq!(update(&conn, reference(&epic), &data).unwrap().repo_id, None);
    }

    #[test]
    fn update_changes_the_fields_and_keeps_the_slug() {
        let conn = open_in_memory();
        let project = project(&conn);
        let epic = create(&conn, ItemKind::Epic, project, &input("Epic")).unwrap();
        let mut changed = input("Renamed");
        changed.slug = epic.slug.clone();
        changed.deadline = Some(1_700_000_000);
        changed.branch = Some("ignored".to_string());

        let updated = update(&conn, reference(&epic), &changed).unwrap();
        assert_eq!(updated.name, "Renamed");
        assert_eq!(updated.slug, "epic");
        assert_eq!(updated.deadline, Some(1_700_000_000));
        assert_eq!(updated.branch, None);
        assert_eq!(updated.status_id, epic.status_id);
    }

    #[test]
    fn update_propagates_a_new_status() {
        let conn = open_in_memory();
        let project = project(&conn);
        let macro_item = create(&conn, ItemKind::Macro, project, &input("macro")).unwrap();
        let task = create(&conn, ItemKind::Task, reference(&macro_item), &input("task")).unwrap();
        let paused = statuses::id_by_name(&conn, "Paused").unwrap();

        let mut changed = input("macro");
        changed.status_id = Some(paused);
        update(&conn, reference(&macro_item), &changed).unwrap();

        assert_eq!(get(&conn, reference(&task)).unwrap().status_id, paused);
    }
}
