//! Writes what was read from GitHub into the database (`spec/data-model.md`, "Sincronización
//! con GitHub"). GitHub is the main source of truth for branches and issues; the database
//! complements them (status, epics, deadlines, notes...).
//!
//! Faro model: a change is one issue, one branch and one macro. Issues never become tasks
//! (the tasks of a change come from its `tasks.md`).
//!
//! - Each open issue is a macro (`macros.issue = '#N'`): the one that already has it (its
//!   `issue` field or the number in its branch), the macro of its branch (linked on
//!   GitHub or named after its number) or, without any, a new macro named after the issue,
//!   in Backlog and without branch. A macro without branch takes the branch of its issue
//!   when it appears.
//! - Each branch without macro becomes a new macro (Triage).
//! - A branch that disappears closes its macro (Done if merged, Canceled if not). A
//!   closed issue closes its macro (Done if completed, Canceled if not planned). A
//!   reopened issue reopens its macro (Backlog), unless its branch was merged. Status
//!   changes propagate as usual.

use std::collections::{HashMap, HashSet};

use rusqlite::{params, Connection};

use super::item_edit::{self, ItemError, ItemInput};
use super::item_ref::{ItemKind, ItemRef};
use super::propagation;
use super::statuses;
use crate::github::{IssueEnd, OpenIssue};

/// Status of a macro created from an issue: the change will be done (spec/data-model.md,
/// "statuses"). Stored data: not translated.
const ISSUE_MACRO_STATUS: &str = "Backlog";

/// What the database follows of a repo, read before asking GitHub.
#[derive(Debug, Default, PartialEq)]
pub struct Tracked {
    /// Branches of open macros that were already seen on GitHub.
    pub open_branches: Vec<String>,
    /// Issues of open macros.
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
    /// Assignees of the open pull request of each branch that has one.
    pub pull_assignees: HashMap<String, Vec<String>>,
    /// Branches whose Faro change is a draft: its spec waits for approval.
    pub spec_pending: HashSet<String>,
}

/// A macro of the repo, as the sync sees it.
#[derive(Debug)]
struct RepoMacro {
    id: i64,
    issue: Option<i64>,
    branch: Option<String>,
}

/// Open items of a repo that come from GitHub.
pub fn tracked(conn: &Connection, repo_id: i64) -> rusqlite::Result<Tracked> {
    let mut stmt = conn.prepare(
        "SELECT m.branch FROM macros m JOIN statuses s ON s.id = m.status_id
         WHERE m.repo_id = ?1 AND m.branch_on_github = 1 AND m.branch IS NOT NULL
           AND s.name NOT IN ('Done', 'Published', 'Canceled')
         ORDER BY m.id",
    )?;
    let open_branches: Vec<String> = stmt.query_map([repo_id], |row| row.get(0))?.collect::<Result<_, _>>()?;
    let mut stmt = conn.prepare(
        "SELECT m.issue FROM macros m JOIN statuses s ON s.id = m.status_id
         WHERE m.repo_id = ?1 AND m.issue IS NOT NULL AND s.name NOT IN ('Done', 'Published', 'Canceled')",
    )?;
    let texts: Vec<String> = stmt.query_map([repo_id], |row| row.get(0))?.collect::<Result<_, _>>()?;
    let mut open_issues: Vec<i64> = texts.iter().filter_map(|text| issue_number(text)).collect();
    open_issues.sort_unstable();
    open_issues.dedup();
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
    let mut macros = repo_macros(&tx, repo_id)?;

    // Open issues first, so a new branch of an issue goes to the issue's macro instead
    // of creating another one.
    for issue in &snapshot.open_issues {
        let branch = branch_of_issue(issue, &snapshot.branches);
        let found = macro_of_issue(&macros, issue.number)
            .or_else(|| branch.and_then(|b| macro_of_branch(&macros, b)).filter(|m| m.issue.is_none()));
        match found {
            Some(found) => {
                let id = found.id;
                let mut sets = Vec::new();
                if found.issue.is_none() {
                    sets.push(("issue", format!("#{}", issue.number)));
                }
                // A macro without branch takes the branch of its issue, if no other has it.
                if let Some(branch) = branch.filter(|b| found.branch.is_none() && macro_of_branch(&macros, b).is_none()) {
                    sets.push(("branch", branch.to_string()));
                }
                for (column, value) in &sets {
                    tx.execute(
                        &format!("UPDATE macros SET {column} = ?1, updated_at = ?2 WHERE id = ?3"),
                        params![value, super::now(), id],
                    )?;
                }
                reopen_if_closed(&tx, id)?;
            }
            None => {
                let title = match issue.title.trim() {
                    "" => format!("#{}", issue.number),
                    title => title.to_string(),
                };
                let mut input = new_item(&title, repo_id, branch);
                input.issue = Some(format!("#{}", issue.number));
                input.status_id = Some(statuses::id_by_name(&tx, ISSUE_MACRO_STATUS)?);
                item_edit::insert(&tx, ItemKind::Macro, project, &input)?;
            }
        }
        macros = repo_macros(&tx, repo_id)?;
    }

    // Branches: a macro per branch, created once.
    for branch in &snapshot.branches {
        let id = match macro_of_branch(&macros, branch) {
            Some(found) => found.id,
            None => item_edit::insert(&tx, ItemKind::Macro, project, &new_item(branch, repo_id, Some(branch)))?.id,
        };
        tx.execute("UPDATE macros SET branch_on_github = 1 WHERE id = ?1", [id])?;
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

    // Issues that ended close their macro.
    let macros = repo_macros(&tx, repo_id)?;
    for (number, end) in &snapshot.ended_issues {
        if let Some(found) = macro_of_issue(&macros, *number) {
            let end = match end {
                IssueEnd::Completed => "Done",
                IssueEnd::NotPlanned => "Canceled",
            };
            close(&tx, ItemRef::new(ItemKind::Macro, found.id), end)?;
        }
    }

    apply_details(&tx, snapshot)?;
    tx.commit()?;
    Ok(())
}

/// What the ToDo list shows of each macro of the repo: assignees of its open issue and
/// of the open pull request of its branch, and whether its Faro spec waits for approval.
/// The assignees of an issue that is no longer open are kept.
fn apply_details(conn: &Connection, snapshot: &RepoSnapshot) -> rusqlite::Result<()> {
    let mut stmt = conn.prepare(
        "SELECT id, issue, branch, branch_on_github FROM macros WHERE repo_id = ?1 AND github_issues = 0",
    )?;
    let rows: Vec<(i64, Option<String>, Option<String>, bool)> = stmt
        .query_map([snapshot.repo_id], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)))?
        .collect::<Result<_, _>>()?;
    for (id, issue, branch, on_github) in rows {
        let number = issue.as_deref().and_then(issue_number);
        if let Some(open) = number.and_then(|n| snapshot.open_issues.iter().find(|i| i.number == n)) {
            conn.execute(
                "UPDATE macros SET issue_assignees = ?1 WHERE id = ?2",
                params![logins(&open.assignees), id],
            )?;
        }
        let branch = branch.filter(|_| on_github);
        let pr_assignees = branch.as_ref().and_then(|b| snapshot.pull_assignees.get(b)).and_then(|a| logins(a));
        let pending = branch.as_ref().is_some_and(|b| snapshot.spec_pending.contains(b));
        conn.execute(
            "UPDATE macros SET pr_assignees = ?1, spec_pending = ?2 WHERE id = ?3",
            params![pr_assignees, pending, id],
        )?;
    }
    Ok(())
}

/// Logins as stored: comma separated, `None` when there are none.
fn logins(list: &[String]) -> Option<String> {
    (!list.is_empty()).then(|| list.join(","))
}

/// Macros of the repo, by id. The "Issues" macros of older versions are left out.
fn repo_macros(conn: &Connection, repo_id: i64) -> rusqlite::Result<Vec<RepoMacro>> {
    let mut stmt = conn.prepare(
        "SELECT id, issue, branch FROM macros WHERE repo_id = ?1 AND github_issues = 0 ORDER BY id",
    )?;
    let rows = stmt.query_map([repo_id], |row| {
        let issue: Option<String> = row.get(1)?;
        Ok(RepoMacro {
            id: row.get(0)?,
            issue: issue.as_deref().and_then(issue_number),
            branch: row.get(2)?,
        })
    })?;
    rows.collect()
}

/// Macro of an issue: the one whose `issue` is that number or, if none, the one whose
/// branch carries it and has no `issue` (the first branch alphabetically).
fn macro_of_issue(macros: &[RepoMacro], number: i64) -> Option<&RepoMacro> {
    macros.iter().find(|m| m.issue == Some(number)).or_else(|| {
        macros
            .iter()
            .filter(|m| m.issue.is_none() && m.branch.as_deref().and_then(branch_number) == Some(number))
            .min_by(|a, b| a.branch.cmp(&b.branch))
    })
}

fn macro_of_branch<'a>(macros: &'a [RepoMacro], branch: &str) -> Option<&'a RepoMacro> {
    macros.iter().find(|m| m.branch.as_deref() == Some(branch))
}

/// An open issue reopens its closed macro (Backlog), unless the macro closed because its
/// branch was merged or deleted: then the branch decides.
fn reopen_if_closed(conn: &Connection, macro_id: i64) -> rusqlite::Result<()> {
    let item = ItemRef::new(ItemKind::Macro, macro_id);
    if !statuses::is_closing(conn, propagation::status_of(conn, item)?)? {
        return Ok(());
    }
    let branch_gone: bool = conn.query_row(
        "SELECT branch IS NOT NULL AND branch_on_github = 0 FROM macros WHERE id = ?1",
        [macro_id],
        |row| row.get(0),
    )?;
    if branch_gone {
        return Ok(());
    }
    propagation::change_status(conn, item, statuses::id_by_name(conn, ISSUE_MACRO_STATUS)?)
}

/// Moves an open item to a closing status (and propagates). Closed items stay as they are.
fn close(conn: &Connection, item: ItemRef, status_name: &str) -> rusqlite::Result<()> {
    if statuses::is_closing(conn, propagation::status_of(conn, item)?)? {
        return Ok(());
    }
    propagation::change_status(conn, item, statuses::id_by_name(conn, status_name)?)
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
    branches
        .iter()
        .filter(|branch| branch_number(branch) == Some(issue.number))
        .min()
        .map(String::as_str)
}

/// Issue number in a branch name: `<number>-…` or `<prefix>/<number>-…`
/// (`feat/109-signal-url` → 109).
pub(crate) fn branch_number(branch: &str) -> Option<i64> {
    let name = match branch.split_once('/') {
        Some((_, rest)) => rest,
        None => branch,
    };
    let (number, _) = name.split_once('-')?;
    if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    number.parse().ok()
}

/// Issue number written in `macros.issue`: `#12`, `12` or the URL of the issue.
pub(crate) fn issue_number(text: &str) -> Option<i64> {
    let text = text.trim();
    let number = match text.rsplit_once("/issues/") {
        Some((_, rest)) => rest,
        None => text.strip_prefix('#').unwrap_or(text),
    };
    number.trim_end_matches('/').parse().ok().filter(|n: &i64| *n > 0)
}

/// New macro of the repo in the default status (Triage).
fn new_item(name: &str, repo_id: i64, branch: Option<&str>) -> ItemInput {
    ItemInput {
        name: name.to_string(),
        slug: String::new(),
        status_id: None,
        deadline: None,
        repo_id: Some(repo_id),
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
            assignees: Vec::new(),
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

    /// Name, status and branch of the macro of an issue.
    fn issue_macro(conn: &Connection, number: i64) -> (String, String, Option<String>) {
        conn.query_row(
            "SELECT m.name, s.name, m.branch FROM macros m JOIN statuses s ON s.id = m.status_id
             WHERE m.issue = ?1",
            [format!("#{number}")],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap()
    }

    fn macro_issue(conn: &Connection, branch: &str) -> Option<String> {
        conn.query_row("SELECT issue FROM macros WHERE branch = ?1", [branch], |row| row.get(0))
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
    fn each_issue_is_its_own_macro_never_a_task() {
        let conn = open_in_memory();
        let repo = setup(&conn);
        let issues = vec![issue(1, "With branch", &["feat/a"]), issue(2, "Without branch", &["gone"]), issue(3, " ", &[])];
        apply(&conn, &snapshot(repo, &["feat/a"], issues)).unwrap();
        assert_eq!(count(&conn, "tasks"), 0);
        // Its branch is new too: one macro, named after the issue.
        assert_eq!(issue_macro(&conn, 1), ("With branch".into(), "Backlog".into(), Some("feat/a".into())));
        // Without branch: a macro of its own, in Backlog.
        assert_eq!(issue_macro(&conn, 2), ("Without branch".into(), "Backlog".into(), None));
        assert_eq!(issue_macro(&conn, 3).0, "#3");
        assert_eq!(count(&conn, "macros"), 3);
        assert_eq!(tracked(&conn, repo).unwrap().open_issues, vec![1, 2, 3]);
        // Nothing is duplicated on the next sync.
        apply(&conn, &snapshot(repo, &["feat/a"], vec![issue(1, "x", &["feat/a"]), issue(2, "y", &[])])).unwrap();
        assert_eq!(count(&conn, "macros"), 3);
    }

    #[test]
    fn a_new_branch_of_an_issue_goes_to_its_macro() {
        let conn = open_in_memory();
        let repo = setup(&conn);
        apply(&conn, &snapshot(repo, &[], vec![issue(5, "Login", &[]), issue(6, "Logout", &[])])).unwrap();
        // Named after its number, or linked on GitHub.
        let issues = vec![issue(5, "Login", &[]), issue(6, "Logout", &["logout-work"])];
        apply(&conn, &snapshot(repo, &["feat/5-login", "logout-work"], issues)).unwrap();
        assert_eq!(issue_macro(&conn, 5), ("Login".into(), "Backlog".into(), Some("feat/5-login".into())));
        assert_eq!(issue_macro(&conn, 6).2.as_deref(), Some("logout-work"));
        assert_eq!(count(&conn, "macros"), 2);
    }

    #[test]
    fn an_issue_and_its_branch_new_at_once_are_one_macro() {
        let conn = open_in_memory();
        let repo = setup(&conn);
        apply(&conn, &snapshot(repo, &["feat/7-x"], vec![issue(7, "Seven", &[])])).unwrap();
        assert_eq!(count(&conn, "macros"), 1);
        assert_eq!(issue_macro(&conn, 7), ("Seven".into(), "Backlog".into(), Some("feat/7-x".into())));
    }

    #[test]
    fn the_issue_named_in_a_branch_belongs_to_its_macro() {
        let conn = open_in_memory();
        let repo = setup(&conn);
        let branches = ["feat/109-url", "fix/109-other", "feat/1090-no", "115-plain", "x/115"];
        apply(&conn, &snapshot(repo, &branches, vec![])).unwrap();
        apply(&conn, &snapshot(repo, &branches, vec![issue(109, "Slash", &[]), issue(115, "Plain", &[])])).unwrap();
        // Several matches: the first branch alphabetically takes the issue.
        assert_eq!(macro_issue(&conn, "feat/109-url").as_deref(), Some("#109"));
        assert_eq!(macro_issue(&conn, "fix/109-other"), None);
        assert_eq!(macro_issue(&conn, "115-plain").as_deref(), Some("#115"));
        assert_eq!(macro_issue(&conn, "x/115"), None);
        assert_eq!(count(&conn, "macros"), 5);
    }

    #[test]
    fn the_issue_written_in_a_macro_is_kept() {
        let conn = open_in_memory();
        let repo = setup(&conn);
        apply(&conn, &snapshot(repo, &["feat/login"], vec![])).unwrap();
        conn.execute(
            "UPDATE macros SET issue = 'https://github.com/o/r/issues/8' WHERE branch = 'feat/login'",
            [],
        )
        .unwrap();
        apply(&conn, &snapshot(repo, &["feat/login"], vec![issue(8, "Login", &[])])).unwrap();
        assert_eq!(count(&conn, "macros"), 1);
        assert_eq!(macro_issue(&conn, "feat/login").as_deref(), Some("https://github.com/o/r/issues/8"));
        assert_eq!(tracked(&conn, repo).unwrap().open_issues, vec![8]);
    }

    #[test]
    fn ended_issues_close_their_macro_and_reopen_it() {
        let conn = open_in_memory();
        let repo = setup(&conn);
        apply(&conn, &snapshot(repo, &[], vec![issue(1, "One", &[]), issue(2, "Two", &[])])).unwrap();
        let mut next = snapshot(repo, &[], vec![]);
        next.ended_issues.insert(1, IssueEnd::Completed);
        next.ended_issues.insert(2, IssueEnd::NotPlanned);
        apply(&conn, &next).unwrap();
        assert_eq!(issue_macro(&conn, 1).1, "Done");
        assert_eq!(issue_macro(&conn, 2).1, "Canceled");
        assert!(tracked(&conn, repo).unwrap().open_issues.is_empty());
        // Each one on its own: reopening one does not touch the other.
        apply(&conn, &snapshot(repo, &[], vec![issue(1, "One", &[])])).unwrap();
        assert_eq!(issue_macro(&conn, 1).1, "Backlog");
        assert_eq!(issue_macro(&conn, 2).1, "Canceled");
    }

    #[test]
    fn a_merged_change_is_not_reopened_by_its_open_issue() {
        let conn = open_in_memory();
        let repo = setup(&conn);
        apply(&conn, &snapshot(repo, &["feat/4-x"], vec![issue(4, "Four", &[])])).unwrap();
        let mut next = snapshot(repo, &[], vec![issue(4, "Four", &[])]);
        next.merged_branches.insert("feat/4-x".to_string());
        apply(&conn, &next).unwrap();
        apply(&conn, &snapshot(repo, &[], vec![issue(4, "Four", &[])])).unwrap();
        assert_eq!(issue_macro(&conn, 4).1, "Done");
    }

    #[test]
    fn reads_issue_numbers() {
        assert_eq!(issue_number("#12"), Some(12));
        assert_eq!(issue_number(" 12 "), Some(12));
        assert_eq!(issue_number("https://github.com/o/r/issues/34"), Some(34));
        assert_eq!(issue_number("abc"), None);
        assert_eq!(branch_number("feat/109-url"), Some(109));
        assert_eq!(branch_number("115-plain"), Some(115));
        assert_eq!(branch_number("x/115"), None);
        assert_eq!(branch_number("feat/-x"), None);
    }

    #[test]
    fn keeps_assignees_and_pending_specs() {
        let conn = open_in_memory();
        let repo = setup(&conn);
        let mut open = issue(5, "Five", &[]);
        open.assignees = vec!["alice".to_string(), "bob".to_string()];
        let mut first = snapshot(repo, &["feat/5-x"], vec![open]);
        first.pull_assignees.insert("feat/5-x".to_string(), vec!["carol".to_string()]);
        first.spec_pending.insert("feat/5-x".to_string());
        apply(&conn, &first).unwrap();
        let details = || -> (Option<String>, Option<String>, bool) {
            conn.query_row(
                "SELECT issue_assignees, pr_assignees, spec_pending FROM macros WHERE branch = 'feat/5-x'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap()
        };
        assert_eq!(details(), (Some("alice,bob".into()), Some("carol".into()), true));

        // Nobody assigned to the issue now, no open pull request and the spec approved.
        apply(&conn, &snapshot(repo, &["feat/5-x"], vec![issue(5, "Five", &[])])).unwrap();
        assert_eq!(details(), (None, None, false));
    }

    #[test]
    fn published_macros_are_not_tracked() {
        let conn = open_in_memory();
        let repo = setup(&conn);
        apply(&conn, &snapshot(repo, &["feat/a"], vec![issue(1, "One", &["feat/a"])])).unwrap();
        let published = statuses::id_by_name(&conn, "Published").unwrap();
        conn.execute("UPDATE macros SET status_id = ?1", [published]).unwrap();
        assert_eq!(tracked(&conn, repo).unwrap(), Tracked::default());
    }
}
