//! GitHub synchronization. Each repo is read with `gh` outside the database lock (it
//! goes to the network) and then applied in one transaction (`db::github_sync`).
//!
//! Runs at startup, every `github.sync_interval_minutes` (`settings.json`, 0 = only at
//! startup), after adding a repo to a project and on demand from the sidebar (*Refresh*
//! in the context menu of a project, which also updates the local clones from their
//! remotes, or its GitHub icon). Only one synchronization runs at
//! a time; the others wait.
//!
//! The result of the last synchronization of each project is kept (`state`), so the
//! frontend can ask for it when it starts: the startup sync may end before its webview
//! listens to the events.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use rusqlite::Connection;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::commands::Database;
use crate::db::github_accounts;
use crate::db::github_sync::{self, RepoSnapshot};
use crate::github::{self, RepoName};
use crate::settings::Settings;

/// Event sent before a synchronization starts.
pub const STARTED_EVENT: &str = "github-sync-started";
/// Event sent when a synchronization ends, with its result.
pub const FINISHED_EVENT: &str = "github-sync-finished";

#[derive(Default)]
pub struct GithubSync {
    running: Mutex<()>,
    state: Mutex<SyncState>,
}

/// Synchronization state of every project, as the frontend shows it.
#[derive(Debug, Clone, Default, Serialize)]
pub struct SyncState {
    /// Projects being synchronized right now.
    pub syncing: Vec<i64>,
    /// Result of the last synchronization of each project that has run at least once.
    pub results: Vec<SyncResult>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SyncResult {
    pub project_id: i64,
    /// `None`: it went well. Otherwise the errors, one per line.
    pub error: Option<String>,
}

impl GithubSync {
    fn update(&self, change: impl FnOnce(&mut SyncState)) {
        let mut state = self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        change(&mut state);
    }
}

/// Current synchronization state of every project.
pub fn state(app: &AppHandle) -> SyncState {
    let sync = app.state::<GithubSync>();
    let state = sync.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    state.clone()
}

/// Synchronizes a project in a background thread (e.g. after adding a repo to it).
pub fn sync_in_background(app: AppHandle, project_id: i64) {
    std::thread::spawn(move || {
        if let Err(error) = sync(&app, Some(project_id), false) {
            eprintln!("GitHub sync failed: {error}");
        }
    });
}

/// Payload of both events. `project_ids`: projects with GitHub repos in this run.
#[derive(Debug, Clone, Serialize)]
pub struct SyncEvent {
    pub project_ids: Vec<i64>,
    /// Only in `FINISHED_EVENT`: projects whose sync failed, with the error.
    pub errors: Vec<SyncError>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SyncError {
    pub project_id: i64,
    pub message: String,
}

/// A repo to synchronize.
struct RepoTarget {
    id: i64,
    project_id: i64,
    name: RepoName,
    /// Login of the account that synchronizes it (`db::github_accounts::resolve`).
    /// `None`: no account, the repo is not synchronized.
    login: Option<String>,
    /// Folder of its local clone, if any (`repos.path`).
    path: Option<String>,
}

/// Synchronizes the GitHub repos of one project, or of all of them (`None`).
/// With `update_local` (*Refresh* of the project context menu) it also brings each local
/// clone up to date with its remotes (`git::update_from_remote`).
/// Returns the errors joined by lines, if any repo failed.
pub fn sync(app: &AppHandle, project_id: Option<i64>, update_local: bool) -> Result<(), String> {
    let state = app.state::<GithubSync>();
    // A poisoned lock only means a panic in another sync; nothing to recover.
    let _running = state.running.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let db = app.state::<Database>();

    let targets = {
        let conn = lock(&db)?;
        github_repos(&conn, project_id).map_err(|e| e.to_string())?
    };
    let mut project_ids: Vec<i64> = targets.iter().map(|t| t.project_id).collect();
    project_ids.dedup();
    if project_ids.is_empty() {
        return Ok(());
    }
    state.update(|current| {
        current.syncing.retain(|id| !project_ids.contains(id));
        current.syncing.extend(&project_ids);
    });
    let _ = app.emit(STARTED_EVENT, SyncEvent { project_ids: project_ids.clone(), errors: Vec::new() });

    let mut errors: Vec<SyncError> = Vec::new();
    // Token of each account, asked to gh once per run.
    let mut tokens: HashMap<String, Result<String, String>> = HashMap::new();
    for target in &targets {
        let repo = format!("{}/{}", target.name.owner, target.name.name);
        if update_local {
            if let Some(path) = &target.path {
                // Independent of the GitHub sync: without an account it uses git's own
                // credentials. The token is asked to gh once per account and run.
                let token = target.login.as_ref().and_then(|login| {
                    tokens.entry(login.to_ascii_lowercase()).or_insert_with(|| github::account_token(login)).clone().ok()
                });
                if let Err(error) = crate::git::update_from_remote(std::path::Path::new(path), token.as_deref()) {
                    errors.push(SyncError { project_id: target.project_id, message: format!("{repo} ({path}): {error}") });
                }
            }
        }
        let Some(login) = &target.login else {
            // Not synchronized; the GitHub icon of the project tells why.
            errors.push(SyncError { project_id: target.project_id, message: format!("{repo}: {}", github::ERROR_NO_ACCOUNT) });
            continue;
        };
        let token = tokens.entry(login.to_ascii_lowercase()).or_insert_with(|| github::account_token(login));
        let result = match token {
            Ok(token) => sync_repo(&db, target, token),
            Err(error) => Err(error.clone()),
        };
        if let Err(message) = result {
            let message = format!("{repo} ({login}): {message}");
            errors.push(SyncError { project_id: target.project_id, message });
            if errors.last().is_some_and(|e| e.message.ends_with(github::ERROR_GH_NOT_FOUND)) {
                // Without gh no other repo can be read either.
                break;
            }
        }
    }

    let result = match errors.is_empty() {
        true => Ok(()),
        false => Err(errors.iter().map(|e| e.message.as_str()).collect::<Vec<_>>().join("\n")),
    };
    state.update(|current| {
        current.syncing.retain(|id| !project_ids.contains(id));
        current.results.retain(|r| !project_ids.contains(&r.project_id));
        for &project_id in &project_ids {
            let messages: Vec<&str> = errors
                .iter()
                .filter(|e| e.project_id == project_id)
                .map(|e| e.message.as_str())
                .collect();
            let error = (!messages.is_empty()).then(|| messages.join("\n"));
            current.results.push(SyncResult { project_id, error });
        }
    });
    let _ = app.emit(FINISHED_EVENT, SyncEvent { project_ids, errors });
    result
}

/// Synchronizes at startup and then periodically, in a background thread.
pub fn start_background(app: AppHandle) {
    std::thread::spawn(move || loop {
        if let Err(error) = sync(&app, None, false) {
            eprintln!("GitHub sync failed: {error}");
        }
        let minutes = app.state::<Settings>().get().github.sync_interval_minutes;
        if minutes == 0 {
            return;
        }
        std::thread::sleep(Duration::from_secs(u64::from(minutes) * 60));
    });
}

fn sync_repo(db: &Database, target: &RepoTarget, token: &str) -> Result<(), String> {
    let repo = &target.name;
    let tracked = {
        let conn = lock(db)?;
        github_sync::tracked(&conn, target.id).map_err(|e| e.to_string())?
    };

    let branches = github::work_branches(token, repo)?;
    let open_issues = github::open_issues(token, repo)?;
    let open_numbers: HashSet<i64> = open_issues.iter().map(|issue| issue.number).collect();
    let ended: Vec<i64> = tracked.open_issues.iter().copied().filter(|n| !open_numbers.contains(n)).collect();
    let ended_issues = github::ended_issues(token, repo, &ended)?;
    let mut merged_branches = HashSet::new();
    for branch in tracked.open_branches.iter().filter(|b| !branches.contains(*b)) {
        if github::branch_merged(token, repo, branch)? {
            merged_branches.insert(branch.clone());
        }
    }

    let pull_assignees = github::open_pull_assignees(token, repo)?;
    let mut spec_pending = HashSet::new();
    let default_branch = github::default_branch(token, repo)?;
    if let Some(gestion) = crate::faro_specs::repo_gestion(token, repo, &default_branch)? {
        for branch in &branches {
            if crate::faro_specs::spec_pending(token, repo, gestion, branch)? {
                spec_pending.insert(branch.clone());
            }
        }
    }

    let snapshot = RepoSnapshot {
        repo_id: target.id,
        branches,
        open_issues,
        ended_issues,
        merged_branches,
        pull_assignees,
        spec_pending,
    };
    let conn = lock(db)?;
    github_sync::apply(&conn, &snapshot).map_err(|e| e.to_string())
}

/// Repos with a github.com URL, of one project (its own and the ones it uses from other
/// projects) or of all, grouped by primary project, with the account of each one. A repo
/// always syncs into its primary project (`db/repos.rs`).
fn github_repos(conn: &Connection, project_id: Option<i64>) -> rusqlite::Result<Vec<RepoTarget>> {
    let mut stmt = conn.prepare(
        "SELECT id, project_id, url, path FROM repos
         WHERE ?1 IS NULL OR project_id = ?1
            OR id IN (SELECT repo_id FROM project_repos WHERE project_id = ?1)
         ORDER BY project_id, id",
    )?;
    let rows = stmt.query_map([project_id], |row| {
        Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?, row.get::<_, String>(2)?, row.get::<_, Option<String>>(3)?))
    })?;
    let mut targets = Vec::new();
    for row in rows {
        let (id, project_id, url, path) = row?;
        if let Some(name) = github::parse_repo_url(&url) {
            let login = github_accounts::resolve(conn, id, &name.owner)?.map(|account| account.login);
            targets.push(RepoTarget { id, project_id, name, login, path });
        }
    }
    Ok(targets)
}

fn lock(db: &Database) -> Result<MutexGuard<'_, Connection>, String> {
    db.0.lock().map_err(|e| e.to_string())
}
