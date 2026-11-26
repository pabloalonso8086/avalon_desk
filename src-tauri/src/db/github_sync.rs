//! Writes what was read from GitHub into the database (`spec/data-model.md`, "Sincronización
//! con GitHub"). GitHub is the main source of truth for branches and issues; the database
//! complements them (status, epics, deadlines, notes...).
//!
//! - Each branch becomes a macro of the repo's project (once).
//! - Each open issue becomes a task: in the macro of its branch (linked on GitHub or,
//!   without link, named after its number) or, without one, in the "Issues" macro of the
//!   repo. Later syncs only move tasks out of the "Issues" macro: a task the user moved
//!   to another macro stays there.
//! - A branch that disappears closes its macro (Done if merged, Canceled if not). A
//!   closed issue closes its task (Done if completed, Canceled if not planned). A
//!   reopened issue reopens its task (Triage). Status changes propagate as usual.

use std::collections::{HashMap, HashSet};

use rusqlite::{params, Connection, OptionalExtension};

use super::item_edit::{self, ItemError, ItemInput};
use super::item_ref::{ItemKind, ItemRef};
use super::propagation;
use super::statuses;
use crate::github::{IssueEnd, OpenIssue};

/// Name of the macro that holds the issues of a repo that have no branch. Stored data:
/// not translated.
pub const ISSUES_MACRO_NAME: &str = "Issues";

/// What the database follows of a repo, read before asking GitHub.
#[derive(Debug, Default, PartialEq)]
pub struct Tracked {
    /// Branches of open macros that were already seen on GitHub.
    pub open_branches: Vec<String>,
    /// Issues of open tasks.
    pub open_issues: Vec<i64>,
}

/// Everything read from GitHub for one repo.
#[derive(Debug, Default)]
pub struct RepoSnapshot {
    pub repo_id: i64,
    /// Branches that can become macros (no default or main branches).
    pub branches: Vec<String>,
    pub open_issues: Vec<OpenIssue>,
    /// Tracked issues that are no longer open, and how they ended.
    pub ended_issues: HashMap<i64, IssueEnd>,
    /// Tracked branches that disappeared after a merged pull request.
    pub merged_branches: HashSet<String>,
}

/// Open items of a repo that come from GitHub.
pub fn tracked(conn: &Connection, repo_id: i64) -> rusqlite::Result<Tracked> {
    let mut stmt = conn.prepare(
        "SELECT m.branch FROM macros m JOIN statuses s ON s.id = m.status_id
         WHERE m.repo_id = ?1 AND m.branch_on_github = 1 AND m.branch IS NOT NULL
           AND s.name NOT IN ('Done', 'Canceled')
         ORDER BY m.id",
    )?;
    let open_branches: Vec<String> = stmt.query_map([repo_id], |row| row.get(0))?.collect::<Result<_, _>>()?;
    let mut stmt = conn.prepare(
        "SELECT DISTINCT t.github_issue FROM tasks t
         JOIN macros m ON m.id = t.macro_id
         JOIN statuses s ON s.id = t.status_id
         WHERE m.repo_id = ?1 AND t.github_issue IS NOT NULL AND s.name NOT IN ('Done', 'Canceled')
         ORDER BY t.github_issue",
    )?;
    let open_issues: Vec<i64> = stmt.query_map([repo_id], |row| row.get(0))?.collect::<Result<_, _>>()?;
    Ok(Tracked {
        open_branches,
        open_issues,
    })
}

/// Applies the snapshot of one repo in a single transaction.
pub fn apply(conn: &Connection, snapshot: &RepoSnapshot) -> Result<(), ItemError> {
    let tx = conn.unchecked_transaction()?;
    let repo_id = snapshot.repo_id;
    let project_id: i64 = tx.query_row("SELECT project_id FROM repos WHERE id = ?1", [repo_id], |row| row.get(0))?;
    let project = ItemRef::new(ItemKind::Project, project_id);

    // Branches: a macro per branch, created once.
    let mut macro_of_branch: HashMap<&str, i64> = HashMap::new();
    for branch in &snapshot.branches {
        let existing: Option<i64> = tx
            .query_row(
                "SELECT id FROM macros WHERE repo_id = ?1 AND branch = ?2 ORDER BY id LIMIT 1",
                params![repo_id, branch],
                |row| row.get(0),
            )
            .optional()?;
        let id = match existing {
            Some(id) => id,
            None => item_edit::insert(&tx, ItemKind::Macro, project, &new_item(branch, Some(repo_id), Some(branch.as_str())))?.id,
        };
        tx.execute("UPDATE macros SET branch_on_github = 1 WHERE id = ?1", [id])?;
        macro_of_branch.insert(branch.as_str(), id);
    }

    // Branches that disappeared from GitHub close their macro.
    let present: HashSet<&str> = snapshot.branches.iter().map(String::as_str).collect();
    let vanished: Vec<(i64, String)> = {
        let mut stmt = tx.prepare(
            "SELECT id, branch FROM macros WHERE repo_id = ?1 AND branch_on_github = 1 AND branch IS NOT NULL",
        )?;
        let rows: Vec<(i64, String)> = stmt
            .query_map([repo_id], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<Result<_, _>>()?;
        rows.into_iter().filter(|(_, branch)| !present.contains(branch.as_str())).collect()
    };
    for (id, branch) in vanished {
        tx.execute("UPDATE macros SET branch_on_github = 0 WHERE id = ?1", [id])?;
        let end = if snapshot.merged_branches.contains(&branch) { "Done" } else { "Canceled" };
        close(&tx, ItemRef::new(ItemKind::Macro, id), end)?;
    }

    // Open issues: a task each, in the macro of its branch or in the "Issues" macro.
    let mut issues_macro: Option<i64> = None;
    for issue in &snapshot.open_issues {
        let branch_macro = branch_of_issue(issue, &snapshot.branches).and_then(|b| macro_of_branch.get(b).copied());
        let title = match issue.title.trim() {
            "" => format!("#{}", issue.number),
            title => title.to_string(),
        };
        match find_task(&tx, repo_id, issue.number)? {
            None => {
                let target = match branch_macro {
                    Some(id) => id,
                    None => issues_macro_id(&tx, repo_id, project, &mut issues_macro)?,
                };
                let task = item_edit::insert(&tx, ItemKind::Task, ItemRef::new(ItemKind::Macro, target), &new_item(&title, None, None))?;
                tx.execute("UPDATE tasks SET github_issue = ?1 WHERE id = ?2", params![issue.number, task.id])?;
            }
            Some((id, macro_id, name)) => {
                let task = ItemRef::new(ItemKind::Task, id);
                if name != title {
                    tx.execute(
                        "UPDATE tasks SET name = ?1, updated_at = ?2 WHERE id = ?3",
                        params![title, super::now(), id],
                    )?;
                }
                // Only tasks still in the "Issues" macro move to their branch: a task the
                // user placed in a macro stays there.
                let target = match branch_macro {
                    Some(target) if target != macro_id && is_issues_macro(&tx, macro_id)? => Some(target),
                    _ => None,
                };
                if let Some(target) = target {
                    tx.execute("UPDATE tasks SET macro_id = ?1 WHERE id = ?2", params![target, id])?;
                    propagation::after_child_removed(&tx, ItemRef::new(ItemKind::Macro, macro_id))?;
                    propagation::propagate_up(&tx, task)?;
                }
                let status = propagation::status_of(&tx, task)?;
                if statuses::is_closing(&tx, status)? {
                    propagation::change_status(&tx, task, statuses::id_by_name(&tx, statuses::DEFAULT_STATUS)?)?;
                }
            }
        }
    }

    // Issues that ended close their task.
    for (number, end) in &snapshot.ended_issues {
        if let Some((id, _, _)) = find_task(&tx, repo_id, *number)? {
            let end = match end {
                IssueEnd::Completed => "Done",
                IssueEnd::NotPlanned => "Canceled",
            };
            close(&tx, ItemRef::new(ItemKind::Task, id), end)?;
        }
    }

    tx.commit()?;
    Ok(())
}

/// Moves an open item to a closing status (and propagates). Closed items stay as they are.
fn close(conn: &Connection, item: ItemRef, status_name: &str) -> rusqlite::Result<()> {
    if statuses::is_closing(conn, propagation::status_of(conn, item)?)? {
        return Ok(());
    }
    propagation::change_status(conn, item, statuses::id_by_name(conn, status_name)?)
}

/// Task of the issue in that repo: id, macro and name.
fn find_task(conn: &Connection, repo_id: i64, issue: i64) -> rusqlite::Result<Option<(i64, i64, String)>> {
    conn.query_row(
        "SELECT t.id, t.macro_id, t.name FROM tasks t JOIN macros m ON m.id = t.macro_id
         WHERE m.repo_id = ?1 AND t.github_issue = ?2
         ORDER BY t.id LIMIT 1",
        params![repo_id, issue],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )
    .optional()
}

/// Branch of an issue, among the work branches of the repo:
/// 1. The one linked on GitHub (linked branch or branch of a pull request that closes it).
/// 2. If none, the one named after its number: `<number>-…` or `<prefix>/<number>-…`
///    (e.g. `feat/109-signal-url` for #109). If several match, the first alphabetically.
fn branch_of_issue<'a>(issue: &OpenIssue, branches: &'a [String]) -> Option<&'a str> {
    let linked = issue
        .branches
        .iter()
        .find_map(|linked| branches.iter().find(|b| *b == linked));
    if let Some(branch) = linked {
        return Some(branch.as_str());
    }
    let prefix = format!("{}-", issue.number);
    branches
        .iter()
        .filter(|branch| {
            let mut parts = branch.splitn(2, '/');
            let first = parts.next().unwrap_or_default();
            match parts.next() {
                Some(rest) => rest.starts_with(&prefix),
                None => first.starts_with(&prefix),
            }
        })
        .min()
        .map(String::as_str)
}

/// Whether the macro is the "Issues" macro of its repo.
fn is_issues_macro(conn: &Connection, macro_id: i64) -> rusqlite::Result<bool> {
    conn.query_row("SELECT github_issues = 1 FROM macros WHERE id = ?1", [macro_id], |row| row.get(0))
}

/// The "Issues" macro of the repo, created the first time it is needed.
fn issues_macro_id(conn: &Connection, repo_id: i64, project: ItemRef, cache: &mut Option<i64>) -> Result<i64, ItemError> {
    if let Some(id) = *cache {
        return Ok(id);
    }
    let existing: Option<i64> = conn
        .query_row(
            "SELECT id FROM macros WHERE repo_id = ?1 AND github_issues = 1 ORDER BY id LIMIT 1",
            [repo_id],
            |row| row.get(0),
        )
        .optional()?;
    let id = match existing {
        Some(id) => id,
        None => {
            let id = item_edit::insert(conn, ItemKind::Macro, project, &new_item(ISSUES_MACRO_NAME, Some(repo_id), None))?.id;
            conn.execute("UPDATE macros SET github_issues = 1 WHERE id = ?1", [id])?;
            id
        }
    };
    *cache = Some(id);
    Ok(id)
}

/// New item in the default status (Triage).
fn new_item(name: &str, repo_id: Option<i64>, branch: Option<&str>) -> ItemInput {
    ItemInput {
        name: name.to_string(),
        slug: String::new(),
        status_id: None,
        deadline: None,
        repo_id,
        branch: branch.map(str::to_string),
        issue: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    fn setup(conn: &Connection) -> i64 {
        let triage = statuses::id_by_name(conn, "Triage").unwrap();
        conn.execute(
            "INSERT INTO projects (name, slug, status_id, created_at, updated_at) VALUES ('p', 'p', ?1, 0, 0)",
            [triage],
        )
        .unwrap();
        let project = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO repos (url, project_id) VALUES ('https://github.com/o/r', ?1)",
            [project],
        )
        .unwrap();
        conn.last_insert_rowid()
    }

    fn snapshot(repo_id: i64, branches: &[&str], issues: Vec<OpenIssue>) -> RepoSnapshot {
        RepoSnapshot {
            repo_id,
            branches: branches.iter().map(|b| b.to_string()).collect(),
            open_issues: issues,
            ..Default::default()
        }
    }

    fn issue(number: i64, title: &str, branches: &[&str]) -> OpenIssue {
        OpenIssue {
            number,
            title: title.to_string(),
            branches: branches.iter().map(|b| b.to_string()).collect(),
        }
    }

    fn macro_status(conn: &Connection, branch: &str) -> String {
        conn.query_row(
            "SELECT s.name FROM macros m JOIN statuses s ON s.id = m.status_id WHERE m.branch = ?1",
            [branch],
            |row| row.get(0),
        )
        .unwrap()
    }

    fn task(conn: &Connection, issue: i64) -> (String, String, String) {
        conn.query_row(
            "SELECT t.name, s.name, m.name FROM tasks t
             JOIN statuses s ON s.id = t.status_id JOIN macros m ON m.id = t.macro_id
             WHERE t.github_issue = ?1",
            [issue],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap()
    }

    fn count(conn: &Connection, table: &str) -> i64 {
        conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| row.get(0)).unwrap()
    }

    #[test]
    fn new_branches_become_macros_once() {
        let conn = open_in_memory();
        let repo = setup(&conn);
        apply(&conn, &snapshot(repo, &["feat/a", "feat/b"], vec![])).unwrap();
        apply(&conn, &snapshot(repo, &["feat/a", "feat/b"], vec![])).unwrap();
        assert_eq!(count(&conn, "macros"), 2);
        assert_eq!(macro_status(&conn, "feat/a"), "Triage");
        assert_eq!(tracked(&conn, repo).unwrap().open_branches, vec!["feat/a", "feat/b"]);
    }

    #[test]
    fn vanished_branches_close_their_macro() {
        let conn = open_in_memory();
        let repo = setup(&conn);
        apply(&conn, &snapshot(repo, &["merged", "dropped"], vec![])).unwrap();
        let mut next = snapshot(repo, &[], vec![]);
        next.merged_branches.insert("merged".to_string());
        apply(&conn, &next).unwrap();
        assert_eq!(macro_status(&conn, "merged"), "Done");
        assert_eq!(macro_status(&conn, "dropped"), "Canceled");
    }

    #[test]
    fn local_only_branches_are_not_closed() {
        let conn = open_in_memory();
        let repo = setup(&conn);
        let triage = statuses::id_by_name(&conn, "Triage").unwrap();
        conn.execute(
            "INSERT INTO macros (name, slug, status_id, created_at, updated_at, project_id, branch, repo_id)
             VALUES ('local', 'local', ?1, 0, 0, 1, 'local', ?2)",
            params![triage, repo],
        )
        .unwrap();
        apply(&conn, &snapshot(repo, &[], vec![])).unwrap();
        assert_eq!(macro_status(&conn, "local"), "Triage");
    }

    #[test]
    fn issues_go_to_their_branch_or_to_the_issues_macro() {
        let conn = open_in_memory();
        let repo = setup(&conn);
        let issues = vec![issue(1, "With branch", &["feat/a"]), issue(2, "Without branch", &["gone"])];
        apply(&conn, &snapshot(repo, &["feat/a"], issues)).unwrap();
        assert_eq!(task(&conn, 1), ("With branch".into(), "Triage".into(), "feat/a".into()));
        assert_eq!(task(&conn, 2), ("Without branch".into(), "Triage".into(), ISSUES_MACRO_NAME.into()));
        assert_eq!(tracked(&conn, repo).unwrap().open_issues, vec![1, 2]);
    }

    #[test]
    fn issues_update_their_task() {
        let conn = open_in_memory();
        let repo = setup(&conn);
        apply(&conn, &snapshot(repo, &["feat/a"], vec![issue(1, "Old", &[]), issue(2, "Two", &[])])).unwrap();

        // Renamed and linked to a branch: the task follows.
        let mut next = snapshot(repo, &["feat/a"], vec![issue(1, "New", &["feat/a"])]);
        next.ended_issues.insert(2, IssueEnd::NotPlanned);
        apply(&conn, &next).unwrap();
        assert_eq!(task(&conn, 1), ("New".into(), "Triage".into(), "feat/a".into()));
        assert_eq!(task(&conn, 2).1, "Canceled");

        // Closed as completed, then reopened.
        let mut next = snapshot(repo, &["feat/a"], vec![]);
        next.ended_issues.insert(1, IssueEnd::Completed);
        apply(&conn, &next).unwrap();
        assert_eq!(task(&conn, 1).1, "Done");
        apply(&conn, &snapshot(repo, &["feat/a"], vec![issue(1, "New", &["feat/a"])])).unwrap();
        assert_eq!(task(&conn, 1).1, "Triage");
        assert_eq!(count(&conn, "tasks"), 2);
    }

    #[test]
    fn issues_without_link_go_to_the_branch_named_after_their_number() {
        let conn = open_in_memory();
        let repo = setup(&conn);
        let branches = ["feat/109-url", "fix/109-other", "feat/1090-no", "115-plain", "x/115"];
        let issues = vec![issue(109, "Slash", &[]), issue(115, "Plain", &[]), issue(7, "None", &[])];
        apply(&conn, &snapshot(repo, &branches, issues)).unwrap();
        // Several matches: the first alphabetically.
        assert_eq!(task(&conn, 109).2, "feat/109-url");
        assert_eq!(task(&conn, 115).2, "115-plain");
        assert_eq!(task(&conn, 7).2, ISSUES_MACRO_NAME);
    }

    #[test]
    fn a_linked_branch_wins_over_the_name() {
        let conn = open_in_memory();
        let repo = setup(&conn);
        let issues = vec![issue(5, "Linked", &["linked"])];
        apply(&conn, &snapshot(repo, &["feat/5-named", "linked"], issues)).unwrap();
        assert_eq!(task(&conn, 5).2, "linked");
    }

    #[test]
    fn tasks_in_the_issues_macro_move_to_their_new_branch() {
        let conn = open_in_memory();
        let repo = setup(&conn);
        apply(&conn, &snapshot(repo, &[], vec![issue(3, "Three", &[])])).unwrap();
        assert_eq!(task(&conn, 3).2, ISSUES_MACRO_NAME);
        apply(&conn, &snapshot(repo, &["feat/3-three"], vec![issue(3, "Three", &[])])).unwrap();
        assert_eq!(task(&conn, 3).2, "feat/3-three");
    }

    #[test]
    fn a_task_placed_by_the_user_stays_in_its_macro() {
        let conn = open_in_memory();
        let repo = setup(&conn);
        apply(&conn, &snapshot(repo, &["feat/a"], vec![issue(4, "Four", &[])])).unwrap();
        let (task_id, macro_a): (i64, i64) = conn
            .query_row(
                "SELECT t.id, m.id FROM tasks t, macros m WHERE t.github_issue = 4 AND m.branch = 'feat/a'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        crate::db::item_move::move_task_to_macro(&conn, task_id, macro_a).unwrap();

        // Neither another linked branch nor losing every branch moves it.
        apply(&conn, &snapshot(repo, &["feat/a", "feat/4-four"], vec![issue(4, "Four", &["feat/4-four"])])).unwrap();
        assert_eq!(task(&conn, 4).2, "feat/a");
        apply(&conn, &snapshot(repo, &["feat/a"], vec![issue(4, "Four", &[])])).unwrap();
        assert_eq!(task(&conn, 4).2, "feat/a");
    }
}
