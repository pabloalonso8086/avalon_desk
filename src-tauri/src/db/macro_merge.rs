//! Links a macro to its GitHub branch and issue, merging it into the macro that already
//! has them (`spec/data-model.md`, "Vincular rama e issue a una macro").
//!
//! The Faro model is one change = one issue = one branch = one macro. When the branch or
//! issue of a macro appears in another macro of the same repo (the sync created it first,
//! or the user picks a branch that already has its macro), both are the same change: the
//! macro being linked is merged into the one that has them, and deleted. Its notes are
//! appended to the surviving macro by the caller (`macro_link.rs`), since they live
//! outside the database.

use rusqlite::{params, Connection, OptionalExtension};

use super::github_sync::{branch_number, issue_number};
use super::item_edit::{self, ItemDetail, ItemError, ItemInput};
use super::item_ref::{ItemKind, ItemRef};
use super::propagation;

/// What `link` did.
#[derive(Debug, Default, PartialEq)]
pub struct Linked {
    /// Macro that holds the branch and issue now: the linked one or, after a merge, the
    /// one it was merged into.
    pub macro_id: i64,
    /// Merged into `macro_id` and deleted.
    pub merged: Option<i64>,
    /// Whether anything changed.
    pub changed: bool,
}

/// The macro as seen by the link. The "Issues" macro of a repo (`github_issues`) is
/// never linked nor merged: it is not a change.
struct MacroLinks {
    repo_id: Option<i64>,
    branch: Option<String>,
    issue: Option<i64>,
}

fn links_of(conn: &Connection, macro_id: i64) -> rusqlite::Result<Option<MacroLinks>> {
    conn.query_row("SELECT repo_id, branch, issue FROM macros WHERE id = ?1 AND github_issues = 0", [macro_id], |row| {
        let issue: Option<String> = row.get(2)?;
        Ok(MacroLinks { repo_id: row.get(0)?, branch: row.get(1)?, issue: issue.as_deref().and_then(issue_number) })
    })
    .optional()
}

/// Other macro of the repo with that branch, if any.
pub fn macro_with_branch(conn: &Connection, repo_id: i64, branch: &str, except: i64) -> rusqlite::Result<Option<i64>> {
    conn.query_row(
        "SELECT id FROM macros WHERE repo_id = ?1 AND branch = ?2 AND id <> ?3 AND github_issues = 0 ORDER BY id LIMIT 1",
        params![repo_id, branch, except],
        |row| row.get(0),
    )
    .optional()
}

/// Other macro of the repo with that issue, if any (`#N`, `N` or the URL of the issue).
fn macro_with_issue(conn: &Connection, repo_id: i64, number: i64, except: i64) -> rusqlite::Result<Option<i64>> {
    let mut stmt = conn.prepare(
        "SELECT id, issue FROM macros WHERE repo_id = ?1 AND issue IS NOT NULL AND id <> ?2 AND github_issues = 0 ORDER BY id",
    )?;
    let rows: Vec<(i64, String)> =
        stmt.query_map(params![repo_id, except], |row| Ok((row.get(0)?, row.get(1)?)))?.collect::<Result<_, _>>()?;
    Ok(rows.into_iter().find(|(_, issue)| issue_number(issue) == Some(number)).map(|(id, _)| id))
}

/// Links a macro to a branch and/or issue created for it (by Claude Code in its
/// terminal). A value the macro already has a different one for is ignored: the link only
/// fills what is missing. If another macro of the repo has that branch or issue, the
/// macro is merged into it. A branch named `<type>/<N>-…` also brings issue `N`.
pub fn link(conn: &Connection, macro_id: i64, branch: Option<&str>, issue: Option<i64>) -> Result<Linked, ItemError> {
    let mut linked = Linked { macro_id, ..Linked::default() };
    let Some(current) = links_of(conn, macro_id)? else {
        return Ok(linked);
    };
    let Some(repo_id) = current.repo_id else {
        return Ok(linked);
    };
    let branch = branch.map(str::trim).filter(|b| !b.is_empty());
    let issue = issue.or_else(|| branch.and_then(branch_number));

    let tx = conn.unchecked_transaction()?;
    if let Some(branch) = branch.filter(|_| current.branch.is_none()) {
        match macro_with_branch(&tx, repo_id, branch, macro_id)? {
            Some(owner) => {
                merge(&tx, macro_id, owner)?;
                linked = Linked { macro_id: owner, merged: Some(macro_id), changed: true };
            }
            None => {
                set(&tx, macro_id, "branch", branch)?;
                linked.changed = true;
            }
        }
    }
    if let Some(number) = issue {
        let survivor = linked.macro_id;
        let has_issue = links_of(&tx, survivor)?.is_some_and(|m| m.issue.is_some());
        if !has_issue {
            match macro_with_issue(&tx, repo_id, number, survivor)? {
                // Only one merge per link: a merged macro does not merge again.
                Some(owner) if linked.merged.is_none() => {
                    merge(&tx, survivor, owner)?;
                    linked = Linked { macro_id: owner, merged: Some(survivor), changed: true };
                }
                Some(_) => {}
                None => {
                    set(&tx, survivor, "issue", &format!("#{number}"))?;
                    linked.changed = true;
                }
            }
        }
    }
    tx.commit()?;
    Ok(linked)
}

/// Updates an item from the popup (`item_edit::update`). A macro given a branch that
/// another macro of its repo already has (the sync created it first) is merged into that
/// one: the edit is saved, keeping its previous branch, and then the merge. Returns the
/// item that remains (the other macro after a merge) and the merged macro, if any.
pub fn update_or_merge(conn: &Connection, item: ItemRef, input: &ItemInput) -> Result<(ItemDetail, Option<i64>), ItemError> {
    let owner = match (item.kind, input.repo_id, input.branch.as_deref().map(str::trim)) {
        (ItemKind::Macro, Some(repo_id), Some(branch)) if !branch.is_empty() => {
            let current = links_of(conn, item.id)?.and_then(|m| m.branch);
            if current.as_deref() == Some(branch) {
                None
            } else {
                macro_with_branch(conn, repo_id, branch, item.id)?
            }
        }
        _ => None,
    };
    let Some(owner) = owner else {
        return Ok((item_edit::update(conn, item, input)?, None));
    };
    let current = links_of(conn, item.id)?.and_then(|m| m.branch);
    item_edit::update(conn, item, &ItemInput { branch: current, ..input.clone() })?;
    let tx = conn.unchecked_transaction()?;
    merge(&tx, item.id, owner)?;
    tx.commit()?;
    Ok((item_edit::get(conn, ItemRef::new(ItemKind::Macro, owner))?, Some(item.id)))
}

/// Fixed column names only (never free text).
fn set(conn: &Connection, macro_id: i64, column: &'static str, value: &str) -> rusqlite::Result<()> {
    conn.execute(
        &format!("UPDATE macros SET {column} = ?1, updated_at = ?2 WHERE id = ?3"),
        params![value, super::now(), macro_id],
    )?;
    Ok(())
}

/// Merges macro `from` into `into` (same repo) and deletes `from`:
/// - Its tasks move to `into`.
/// - `into` takes the epic, branch, issue, deadline and labels of `from` when it has none.
/// - Statuses are recalculated as after a move (`item_move.rs`).
/// The caller handles the notes and the transaction.
pub fn merge(conn: &Connection, from: i64, into: i64) -> Result<(), ItemError> {
    if from == into {
        return Ok(());
    }
    let (from_epic, from_branch, from_issue, from_deadline): (Option<i64>, Option<String>, Option<String>, Option<i64>) =
        conn.query_row(
            "SELECT epic_id, branch, issue, deadline FROM macros WHERE id = ?1",
            [from],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )?;
    let into_epic: Option<i64> = conn.query_row("SELECT epic_id FROM macros WHERE id = ?1", [into], |row| row.get(0))?;
    let old_parent = propagation::parent_of(conn, ItemRef::new(ItemKind::Macro, from))?;
    let now = super::now();

    conn.execute(
        "UPDATE macros SET branch = COALESCE(branch, ?1), issue = COALESCE(issue, ?2), deadline = COALESCE(deadline, ?3),
         updated_at = ?4 WHERE id = ?5",
        params![from_branch, from_issue, from_deadline, now, into],
    )?;
    let moved_epic = into_epic.is_none() && from_epic.is_some();
    if moved_epic {
        conn.execute(
            "UPDATE macros SET project_id = NULL, epic_id = ?1 WHERE id = ?2",
            params![from_epic, into],
        )?;
    }
    let tasks: Vec<i64> = {
        let mut stmt = conn.prepare("SELECT id FROM tasks WHERE macro_id = ?1 ORDER BY id")?;
        let rows = stmt.query_map([from], |row| row.get(0))?.collect::<Result<_, _>>()?;
        rows
    };
    conn.execute("UPDATE tasks SET macro_id = ?1, updated_at = ?2 WHERE macro_id = ?3", params![into, now, from])?;
    // Its labels go to `into` (the ones `into` already has are dropped).
    conn.execute(
        "UPDATE OR IGNORE items_labels SET item_id = ?1 WHERE item_type = 'macro' AND item_id = ?2",
        params![into, from],
    )?;
    conn.execute("DELETE FROM items_labels WHERE item_type = 'macro' AND item_id = ?1", [from])?;
    conn.execute("DELETE FROM macros WHERE id = ?1", [from])?;

    if let Some(&task) = tasks.first() {
        propagation::propagate_up(conn, ItemRef::new(ItemKind::Task, task))?;
    }
    propagation::propagate_up(conn, ItemRef::new(ItemKind::Macro, into))?;
    if let Some(parent) = old_parent {
        propagation::after_child_removed(conn, parent)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::db::statuses;

    fn setup(conn: &Connection) -> (i64, i64) {
        let triage = statuses::id_by_name(conn, "Triage").unwrap();
        conn.execute(
            "INSERT INTO projects (name, slug, status_id, created_at, updated_at) VALUES ('p', 'p', ?1, 0, 0)",
            [triage],
        )
        .unwrap();
        let project = conn.last_insert_rowid();
        conn.execute("INSERT INTO repos (url, project_id) VALUES ('https://github.com/o/r', ?1)", [project]).unwrap();
        (project, conn.last_insert_rowid())
    }

    fn add_macro(conn: &Connection, project: i64, repo: i64, slug: &str, branch: Option<&str>, issue: Option<&str>) -> i64 {
        let triage = statuses::id_by_name(conn, "Triage").unwrap();
        conn.execute(
            "INSERT INTO macros (name, slug, status_id, created_at, updated_at, project_id, repo_id, branch, issue)
             VALUES (?1, ?1, ?2, 0, 0, ?3, ?4, ?5, ?6)",
            params![slug, triage, project, repo, branch, issue],
        )
        .unwrap();
        conn.last_insert_rowid()
    }

    fn add_task(conn: &Connection, macro_id: i64, slug: &str) -> i64 {
        let triage = statuses::id_by_name(conn, "Triage").unwrap();
        conn.execute(
            "INSERT INTO tasks (name, slug, status_id, created_at, updated_at, macro_id) VALUES (?1, ?1, ?2, 0, 0, ?3)",
            params![slug, triage, macro_id],
        )
        .unwrap();
        conn.last_insert_rowid()
    }

    fn branch_and_issue(conn: &Connection, id: i64) -> (Option<String>, Option<String>) {
        conn.query_row("SELECT branch, issue FROM macros WHERE id = ?1", [id], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
    }

    fn exists(conn: &Connection, id: i64) -> bool {
        conn.query_row("SELECT COUNT(*) FROM macros WHERE id = ?1", [id], |row| row.get::<_, i64>(0)).unwrap() == 1
    }

    #[test]
    fn fills_branch_and_issue_from_the_branch_name() {
        let conn = open_in_memory();
        let (project, repo) = setup(&conn);
        let id = add_macro(&conn, project, repo, "export", None, None);
        let linked = link(&conn, id, Some("feat/12-export"), None).unwrap();
        assert_eq!(linked, Linked { macro_id: id, merged: None, changed: true });
        assert_eq!(branch_and_issue(&conn, id), (Some("feat/12-export".into()), Some("#12".into())));
    }

    #[test]
    fn keeps_what_the_macro_already_has() {
        let conn = open_in_memory();
        let (project, repo) = setup(&conn);
        let id = add_macro(&conn, project, repo, "export", Some("feat/1-a"), Some("#1"));
        let linked = link(&conn, id, Some("feat/2-b"), Some(2)).unwrap();
        assert!(!linked.changed);
        assert_eq!(branch_and_issue(&conn, id), (Some("feat/1-a".into()), Some("#1".into())));
    }

    #[test]
    fn merges_into_the_macro_that_has_the_branch() {
        let conn = open_in_memory();
        let (project, repo) = setup(&conn);
        let old = add_macro(&conn, project, repo, "export", None, None);
        let task = add_task(&conn, old, "t");
        let synced = add_macro(&conn, project, repo, "hotfix-v2", Some("hotfix/7-v2"), None);
        let linked = link(&conn, old, Some("hotfix/7-v2"), None).unwrap();
        assert_eq!(linked, Linked { macro_id: synced, merged: Some(old), changed: true });
        assert!(!exists(&conn, old));
        let owner: i64 = conn.query_row("SELECT macro_id FROM tasks WHERE id = ?1", [task], |row| row.get(0)).unwrap();
        assert_eq!(owner, synced);
        assert_eq!(branch_and_issue(&conn, synced), (Some("hotfix/7-v2".into()), Some("#7".into())));
    }

    #[test]
    fn merges_into_the_macro_that_has_the_issue() {
        let conn = open_in_memory();
        let (project, repo) = setup(&conn);
        let old = add_macro(&conn, project, repo, "export", None, None);
        let from_issue = add_macro(&conn, project, repo, "issue-9", None, Some("#9"));
        let linked = link(&conn, old, Some("feat/9-export"), None).unwrap();
        assert_eq!(linked, Linked { macro_id: from_issue, merged: Some(old), changed: true });
        assert!(!exists(&conn, old));
        assert_eq!(branch_and_issue(&conn, from_issue), (Some("feat/9-export".into()), Some("#9".into())));
    }

    fn input(name: &str, repo: i64, branch: &str) -> ItemInput {
        ItemInput {
            name: name.into(),
            slug: String::new(),
            status_id: None,
            deadline: Some(99),
            repo_id: Some(repo),
            branch: Some(branch.into()),
            issue: None,
        }
    }

    #[test]
    fn choosing_a_branch_of_another_macro_merges_into_it() {
        let conn = open_in_memory();
        let (project, repo) = setup(&conn);
        let old = add_macro(&conn, project, repo, "export", None, None);
        add_task(&conn, old, "t");
        let synced = add_macro(&conn, project, repo, "hotfix-v2", Some("hotfix/7-v2"), None);
        let (detail, merged) =
            update_or_merge(&conn, ItemRef::new(ItemKind::Macro, old), &input("export", repo, "hotfix/7-v2")).unwrap();
        assert_eq!((detail.id, merged), (synced, Some(old)));
        assert!(!exists(&conn, old));
        // The edit of the merged macro (deadline) reaches the survivor.
        let deadline: Option<i64> =
            conn.query_row("SELECT deadline FROM macros WHERE id = ?1", [synced], |row| row.get(0)).unwrap();
        assert_eq!(deadline, Some(99));
    }

    #[test]
    fn choosing_a_free_branch_is_a_plain_update() {
        let conn = open_in_memory();
        let (project, repo) = setup(&conn);
        let id = add_macro(&conn, project, repo, "export", None, None);
        let (detail, merged) =
            update_or_merge(&conn, ItemRef::new(ItemKind::Macro, id), &input("export", repo, "feat/free")).unwrap();
        assert_eq!((detail.id, merged), (id, None));
        assert_eq!(branch_and_issue(&conn, id).0, Some("feat/free".into()));
    }

    #[test]
    fn a_merge_takes_the_epic_when_the_target_has_none() {
        let conn = open_in_memory();
        let (project, repo) = setup(&conn);
        let triage = statuses::id_by_name(&conn, "Triage").unwrap();
        conn.execute(
            "INSERT INTO epics (name, slug, status_id, created_at, updated_at, project_id) VALUES ('e', 'e', ?1, 0, 0, ?2)",
            params![triage, project],
        )
        .unwrap();
        let epic = conn.last_insert_rowid();
        let old = add_macro(&conn, project, repo, "export", None, None);
        conn.execute("UPDATE macros SET project_id = NULL, epic_id = ?1 WHERE id = ?2", params![epic, old]).unwrap();
        let synced = add_macro(&conn, project, repo, "new", Some("feat/x"), None);
        merge(&conn, old, synced).unwrap();
        let (epic_id, project_id): (Option<i64>, Option<i64>) = conn
            .query_row("SELECT epic_id, project_id FROM macros WHERE id = ?1", [synced], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap();
        assert_eq!((epic_id, project_id), (Some(epic), None));
    }
}
