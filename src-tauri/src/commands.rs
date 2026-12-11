//! Tauri commands exposed to the frontend.
//!
//! Errors are returned as strings. Known business errors use a stable code
//! (e.g. `project_name_required`, `repo_url_exists`) that the frontend translates.

use std::path::Path;
use std::sync::Mutex;

use rusqlite::Connection;
use tauri::{AppHandle, Manager, State};

use crate::claude_launch::ClaudeLaunch;
use crate::db::commands::{self as saved_commands, Command, CommandInput, CommandType};
use crate::db::dashboard::{self, DashboardCounts};
use crate::db::github_accounts::{self, GithubAccount, OwnerRule};
use crate::db::item_edit::{self, ItemDetail, ItemInput};
use crate::db::item_move;
use crate::db::macro_merge;
use crate::db::item_ref::{ItemKind, ItemRef};
use crate::db::items::{self, ProjectTree};
use crate::db::projects::{self, ProjectCatalogEntry, ProjectDetail, ProjectInput, ProjectMenuEntry};
use crate::db::repos::{self, LinkableRepo, Repo};
use crate::db::statuses::{self, Status};
use crate::explorer::{self, DirEntry};
use crate::explorer_watch::{ExplorerChange, ExplorerWatchers};
use crate::git::{self, Branch};
use crate::github::{self, AccountCheck, GhLogin};
use crate::macro_link;
use crate::mcp::McpServer;
use crate::notes::Notes;
use crate::settings::{AppSettings, MainViewLayout, PanelSize, Settings};
use crate::terminal::{TerminalEvent, Terminals};

pub struct Database(pub Mutex<Connection>);

/// Error returned when creating a repo without URL.
const ERROR_REPO_URL_REQUIRED: &str = "repo_url_required";
/// Detecting the account of a repo whose URL is not from github.com.
const ERROR_NOT_GITHUB: &str = "github_not_a_repo";

fn to_message(error: impl std::fmt::Display) -> String {
    error.to_string()
}

/// Trims the text and turns an empty one into `None`.
fn optional_text(value: Option<String>) -> Option<String> {
    value.map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

#[tauri::command]
pub fn list_projects(db: State<'_, Database>) -> Result<Vec<ProjectMenuEntry>, String> {
    let conn = db.0.lock().map_err(to_message)?;
    projects::list_menu(&conn).map_err(to_message)
}

#[tauri::command]
pub fn list_project_catalog(db: State<'_, Database>) -> Result<Vec<ProjectCatalogEntry>, String> {
    let conn = db.0.lock().map_err(to_message)?;
    projects::list_catalog(&conn).map_err(to_message)
}

#[tauri::command]
pub fn get_project(db: State<'_, Database>, id: i64) -> Result<ProjectDetail, String> {
    let conn = db.0.lock().map_err(to_message)?;
    projects::get(&conn, id).map_err(to_message)
}

#[tauri::command]
pub fn create_project(db: State<'_, Database>, input: ProjectInput) -> Result<ProjectDetail, String> {
    let conn = db.0.lock().map_err(to_message)?;
    projects::create(&conn, &input).map_err(to_message)
}

#[tauri::command]
pub fn update_project(db: State<'_, Database>, id: i64, input: ProjectInput) -> Result<ProjectDetail, String> {
    let conn = db.0.lock().map_err(to_message)?;
    projects::update(&conn, id, &input).map_err(to_message)
}

/// Epics, macros and tasks of one project, for the ToDo view.
#[tauri::command]
pub fn get_project_tree(db: State<'_, Database>, project_id: i64) -> Result<ProjectTree, String> {
    let conn = db.0.lock().map_err(to_message)?;
    items::project_tree(&conn, project_id).map_err(to_message)
}

#[tauri::command]
pub fn list_statuses(db: State<'_, Database>) -> Result<Vec<Status>, String> {
    let conn = db.0.lock().map_err(to_message)?;
    statuses::list(&conn).map_err(to_message)
}

/// Changes the description of a status, the only field editable from Settings > Statuses.
#[tauri::command]
pub fn update_status_description(db: State<'_, Database>, id: i64, description: String) -> Result<Status, String> {
    let conn = db.0.lock().map_err(to_message)?;
    statuses::update_description(&conn, id, &description).map_err(to_message)
}

/// Totals of projects, epics and macros for the Home dashboard.
#[tauri::command]
pub fn get_dashboard_counts(db: State<'_, Database>) -> Result<DashboardCounts, String> {
    let conn = db.0.lock().map_err(to_message)?;
    dashboard::counts(&conn).map_err(to_message)
}

/// Types a command can have (consola, agente), for the dropdown of Settings > Commands.
#[tauri::command]
pub fn list_command_types(db: State<'_, Database>) -> Result<Vec<CommandType>, String> {
    let conn = db.0.lock().map_err(to_message)?;
    saved_commands::list_types(&conn).map_err(to_message)
}

#[tauri::command]
pub fn list_commands(db: State<'_, Database>) -> Result<Vec<Command>, String> {
    let conn = db.0.lock().map_err(to_message)?;
    saved_commands::list(&conn).map_err(to_message)
}

#[tauri::command]
pub fn create_command(db: State<'_, Database>, input: CommandInput) -> Result<Command, String> {
    let conn = db.0.lock().map_err(to_message)?;
    saved_commands::create(&conn, &input).map_err(to_message)
}

#[tauri::command]
pub fn update_command(db: State<'_, Database>, id: i64, input: CommandInput) -> Result<Command, String> {
    let conn = db.0.lock().map_err(to_message)?;
    saved_commands::update(&conn, id, &input).map_err(to_message)
}

#[tauri::command]
pub fn delete_command(db: State<'_, Database>, id: i64) -> Result<(), String> {
    let conn = db.0.lock().map_err(to_message)?;
    saved_commands::delete(&conn, id).map_err(to_message)
}

/// Repos of a project.
#[tauri::command]
pub fn list_repos(db: State<'_, Database>, project_id: i64) -> Result<Vec<Repo>, String> {
    let conn = db.0.lock().map_err(to_message)?;
    repos::list(&conn, project_id).map_err(to_message)
}

/// Creates a repo of a project (a repo cannot exist without project) and then
/// synchronizes the project with GitHub in the background.
#[tauri::command]
pub fn create_repo(
    app: AppHandle,
    db: State<'_, Database>,
    project_id: i64,
    url: String,
    path: Option<String>,
) -> Result<Repo, String> {
    let url = url.trim();
    if url.is_empty() {
        return Err(ERROR_REPO_URL_REQUIRED.to_string());
    }
    let path = optional_text(path);
    let repo = {
        let conn = db.0.lock().map_err(to_message)?;
        repos::create(&conn, project_id, url, path.as_deref()).map_err(to_message)?
    };
    crate::github_sync::sync_in_background(app, project_id);
    Ok(repo)
}

/// Changes the local path of a repo.
#[tauri::command]
pub fn update_repo_path(db: State<'_, Database>, id: i64, path: Option<String>) -> Result<(), String> {
    let path = optional_text(path);
    let conn = db.0.lock().map_err(to_message)?;
    repos::update_path(&conn, id, path.as_deref()).map_err(to_message)
}

/// Repos of other projects that the project can add to its workspace.
#[tauri::command]
pub fn list_linkable_repos(db: State<'_, Database>, project_id: i64) -> Result<Vec<LinkableRepo>, String> {
    let conn = db.0.lock().map_err(to_message)?;
    repos::list_linkable(&conn, project_id).map_err(to_message)
}

/// Adds an existing repo of another project to the workspace of a project.
#[tauri::command]
pub fn link_repo(db: State<'_, Database>, project_id: i64, repo_id: i64) -> Result<(), String> {
    let conn = db.0.lock().map_err(to_message)?;
    repos::link(&conn, project_id, repo_id).map_err(to_message)
}

/// Removes a repo added to a project (`repo_primary_project`, `repo_in_use`).
#[tauri::command]
pub fn unlink_repo(db: State<'_, Database>, project_id: i64, repo_id: i64) -> Result<(), String> {
    let conn = db.0.lock().map_err(to_message)?;
    repos::unlink(&conn, project_id, repo_id).map_err(to_message)
}

/// Changes the role and the description of a repo (`repo_unknown_role`).
#[tauri::command]
pub fn update_repo_details(
    db: State<'_, Database>,
    id: i64,
    role: Option<String>,
    description: Option<String>,
) -> Result<(), String> {
    let conn = db.0.lock().map_err(to_message)?;
    repos::update_details(&conn, id, role.as_deref(), description.as_deref()).map_err(to_message)
}

/// Whether the path is an existing folder. Used to flag (not block) wrong repo paths.
#[tauri::command]
pub fn path_exists(path: String) -> bool {
    let path = path.trim();
    !path.is_empty() && Path::new(path).is_dir()
}

/// Settings from `settings.json`.
#[tauri::command]
pub fn get_settings(settings: State<'_, Settings>) -> AppSettings {
    settings.get()
}

/// Saves the sidebar width in `settings.json` (clamped to its limits).
#[tauri::command]
pub fn set_sidebar_width(settings: State<'_, Settings>, width: u32) -> Result<PanelSize, String> {
    settings.set_sidebar_width(width).map_err(to_message)
}

/// Saves the interface theme in `settings.json` and returns the stored one.
#[tauri::command]
pub fn set_theme(settings: State<'_, Settings>, theme: String) -> Result<String, String> {
    settings.set_theme(&theme).map_err(to_message)
}

/// Saves whether `main`, `develop` and `master` are hidden in the item popup.
#[tauri::command]
pub fn set_hide_main_branches(settings: State<'_, Settings>, hide: bool) -> Result<bool, String> {
    settings.set_hide_main_branches(hide).map_err(to_message)
}

/// Direct children of a folder, for the file explorer of the project view.
#[tauri::command]
pub fn list_dir(path: String) -> Result<Vec<DirEntry>, String> {
    explorer::list_dir(Path::new(path.trim())).map_err(to_message)
}

/// Watches a folder recursively. The folders whose contents change (entries created,
/// deleted or renamed) arrive through `on_change`. Returns the watch id.
#[tauri::command]
pub fn explorer_watch(
    watchers: State<'_, ExplorerWatchers>,
    path: String,
    on_change: tauri::ipc::Channel<ExplorerChange>,
) -> Result<u32, String> {
    watchers.watch(Path::new(path.trim()), on_change)
}

#[tauri::command]
pub fn explorer_unwatch(watchers: State<'_, ExplorerWatchers>, id: u32) {
    watchers.unwatch(id);
}

/// Saves which side columns of the project view are visible (ToDo, file explorer).
#[tauri::command]
pub fn set_main_view_panels(
    settings: State<'_, Settings>,
    todo_visible: bool,
    explorer_visible: bool,
) -> Result<MainViewLayout, String> {
    settings
        .set_main_view_panels(todo_visible, explorer_visible)
        .map_err(to_message)
}

/// Epic, macro or task, for the item popup. Projects are not supported (`item_not_editable`).
#[tauri::command]
pub fn get_item(db: State<'_, Database>, kind: ItemKind, id: i64) -> Result<ItemDetail, String> {
    let conn = db.0.lock().map_err(to_message)?;
    item_edit::get(&conn, ItemRef::new(kind, id)).map_err(to_message)
}

/// Creates an epic, macro or task under `parent`, propagating its status up.
#[tauri::command]
pub fn create_item(
    db: State<'_, Database>,
    kind: ItemKind,
    parent: ItemRef,
    input: ItemInput,
) -> Result<ItemDetail, String> {
    let conn = db.0.lock().map_err(to_message)?;
    item_edit::create(&conn, kind, parent, &input).map_err(to_message)
}

/// Updates an epic, macro or task, propagating a new status down and up. A macro given
/// the branch of another macro of its repo is merged into it (notes included): the other
/// macro is returned.
#[tauri::command]
pub fn update_item(
    app: AppHandle,
    db: State<'_, Database>,
    kind: ItemKind,
    id: i64,
    input: ItemInput,
) -> Result<ItemDetail, String> {
    let (detail, merged) = {
        let conn = db.0.lock().map_err(to_message)?;
        macro_merge::update_or_merge(&conn, ItemRef::new(kind, id), &input).map_err(to_message)?
    };
    if let Some(from) = merged {
        macro_link::after_merge(&app, from, detail.id);
    }
    Ok(detail)
}

/// Moves a macro (with its tasks) into an epic of the same project. Returns the macro.
#[tauri::command]
pub fn move_macro_to_epic(db: State<'_, Database>, macro_id: i64, epic_id: i64) -> Result<ItemDetail, String> {
    let conn = db.0.lock().map_err(to_message)?;
    item_move::move_macro_to_epic(&conn, macro_id, epic_id).map_err(to_message)
}

/// Moves a task into a macro of the same project. Returns the task.
#[tauri::command]
pub fn move_task_to_macro(db: State<'_, Database>, task_id: i64, macro_id: i64) -> Result<ItemDetail, String> {
    let conn = db.0.lock().map_err(to_message)?;
    item_move::move_task_to_macro(&conn, task_id, macro_id).map_err(to_message)
}

/// Creates an epic in the project of the macro and moves the macro into it. Returns the epic.
#[tauri::command]
pub fn create_epic_for_macro(db: State<'_, Database>, macro_id: i64, input: ItemInput) -> Result<ItemDetail, String> {
    let conn = db.0.lock().map_err(to_message)?;
    item_move::create_epic_for_macro(&conn, macro_id, &input).map_err(to_message)
}

/// Local and remote branches of the repo cloned in `path`. Async: it runs git.
#[tauri::command]
pub async fn list_branches(path: String) -> Result<Vec<Branch>, String> {
    git::list_branches(Path::new(path.trim())).map_err(to_message)
}

/// Branch checked out in `path` (`None` when HEAD is detached). Async: it runs git.
#[tauri::command]
pub async fn current_branch(path: String) -> Result<Option<String>, String> {
    git::current_branch(Path::new(path.trim())).map_err(to_message)
}

/// Synchronizes the GitHub repos of a project now (sidebar: GitHub icon, or *Refresh* with
/// `update_local` to also update the local clones from their remotes). Waits if another
/// synchronization is running. Progress also arrives as `github-sync-*` events.
#[tauri::command]
pub async fn github_sync(app: AppHandle, project_id: i64, update_local: bool) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || crate::github_sync::sync(&app, Some(project_id), update_local))
        .await
        .map_err(to_message)?
}

/// Synchronization state of every project: running now and result of the last one.
#[tauri::command]
pub fn github_sync_state(app: AppHandle) -> crate::github_sync::SyncState {
    crate::github_sync::state(&app)
}

/// Faro specs of a macro, read from GitHub (see `faro_specs`).
#[tauri::command]
pub async fn macro_specs(app: AppHandle, macro_id: i64) -> Result<crate::faro_specs::MacroSpecs, String> {
    let target = {
        let db = app.state::<Database>();
        let conn = db.0.lock().map_err(to_message)?;
        crate::faro_specs::macro_repo(&conn, macro_id)?
    };
    tauri::async_runtime::spawn_blocking(move || crate::faro_specs::read(target))
        .await
        .map_err(to_message)?
}

/// GitHub accounts of Avalon (only their logins: the tokens stay in `gh`).
#[tauri::command]
pub fn list_github_accounts(db: State<'_, Database>) -> Result<Vec<GithubAccount>, String> {
    let conn = db.0.lock().map_err(to_message)?;
    github_accounts::list(&conn).map_err(to_message)
}

/// Accounts logged in to `gh` for github.com, to choose one when adding an account.
#[tauri::command]
pub async fn list_gh_logins() -> Result<Vec<GhLogin>, String> {
    tauri::async_runtime::spawn_blocking(github::gh_logins).await.map_err(to_message)?
}

/// Opens a console with `gh auth login` to log in to a new account.
#[tauri::command]
pub fn open_gh_login() -> Result<(), String> {
    github::open_login_console()
}

/// Adds an account logged in to `gh`. Fails with `github_account_exists` or
/// `github_account_login_required`.
#[tauri::command]
pub fn add_github_account(db: State<'_, Database>, label: String, login: String) -> Result<GithubAccount, String> {
    let conn = db.0.lock().map_err(to_message)?;
    github_accounts::create(&conn, &label, &login)
}

/// Removes an account from Avalon. It stays logged in to `gh`.
#[tauri::command]
pub fn remove_github_account(db: State<'_, Database>, id: i64) -> Result<(), String> {
    let conn = db.0.lock().map_err(to_message)?;
    github_accounts::delete(&conn, id).map_err(to_message)
}

#[tauri::command]
pub fn set_default_github_account(db: State<'_, Database>, id: i64) -> Result<(), String> {
    let mut conn = db.0.lock().map_err(to_message)?;
    github_accounts::set_default(&mut conn, id).map_err(to_message)
}

/// Checks an account against GitHub (token, permissions, avatar).
#[tauri::command]
pub async fn verify_github_account(login: String) -> Result<AccountCheck, String> {
    tauri::async_runtime::spawn_blocking(move || github::verify_account(&login)).await.map_err(to_message)
}

#[tauri::command]
pub fn list_github_owner_rules(db: State<'_, Database>) -> Result<Vec<OwnerRule>, String> {
    let conn = db.0.lock().map_err(to_message)?;
    github_accounts::list_owner_rules(&conn).map_err(to_message)
}

/// Creates or replaces the account of an owner. Fails with `github_owner_required`.
#[tauri::command]
pub fn set_github_owner_rule(db: State<'_, Database>, owner: String, account_id: i64) -> Result<OwnerRule, String> {
    let conn = db.0.lock().map_err(to_message)?;
    github_accounts::set_owner_rule(&conn, &owner, account_id)
}

#[tauri::command]
pub fn delete_github_owner_rule(db: State<'_, Database>, owner: String) -> Result<(), String> {
    let conn = db.0.lock().map_err(to_message)?;
    github_accounts::delete_owner_rule(&conn, &owner).map_err(to_message)
}

/// Chooses the account of a repo (`None`: owner rule or default account).
#[tauri::command]
pub fn set_repo_github_account(db: State<'_, Database>, repo_id: i64, account_id: Option<i64>) -> Result<(), String> {
    let conn = db.0.lock().map_err(to_message)?;
    github_accounts::set_repo_account(&conn, repo_id, account_id).map_err(to_message)
}

/// First account (default one first) that can read the repo of `url`. `None` if none can.
/// Fails with `github_not_a_repo` when the URL is not from github.com.
#[tauri::command]
pub async fn detect_repo_github_account(app: AppHandle, url: String) -> Result<Option<i64>, String> {
    let repo = github::parse_repo_url(&url).ok_or_else(|| ERROR_NOT_GITHUB.to_string())?;
    let mut accounts = {
        let db = app.state::<Database>();
        let conn = db.0.lock().map_err(to_message)?;
        github_accounts::list(&conn).map_err(to_message)?
    };
    accounts.sort_by_key(|account| !account.is_default);
    tauri::async_runtime::spawn_blocking(move || {
        let mut last_error = None;
        for account in accounts {
            let token = match github::account_token(&account.login) {
                Ok(token) => token,
                Err(error) => {
                    last_error = Some(error);
                    continue;
                }
            };
            match github::has_access(&token, &repo) {
                Ok(true) => return Ok(Some(account.id)),
                Ok(false) => {}
                Err(error) => last_error = Some(error),
            }
        }
        // No account with access. If every try failed for other reasons, say why.
        match last_error {
            Some(error) if error == github::ERROR_GH_NOT_FOUND => Err(error),
            _ => Ok(None),
        }
    })
    .await
    .map_err(to_message)?
}

/// Notes of an item (`<item_type>_<id>.md`). Creates the empty file the first time.
#[tauri::command]
pub fn open_note(notes: State<'_, Notes>, kind: ItemKind, id: i64) -> Result<String, String> {
    notes.open(ItemRef::new(kind, id)).map_err(to_message)
}

/// Absolute path of the notes file of an item (created empty if missing).
#[tauri::command]
pub fn note_path(notes: State<'_, Notes>, kind: ItemKind, id: i64) -> Result<String, String> {
    let path = notes.existing_path(ItemRef::new(kind, id)).map_err(to_message)?;
    Ok(path.to_string_lossy().into_owned())
}

/// Replaces the notes of an item.
#[tauri::command]
pub fn save_note(notes: State<'_, Notes>, kind: ItemKind, id: i64, content: String) -> Result<(), String> {
    notes.save(ItemRef::new(kind, id), &content).map_err(to_message)
}

/// Writes the workspace files of the terminal of `repo_id` in `project_id` and returns the
/// command line that launches Claude Code with them (`claude_launch.rs`). Fails with
/// `claude_repo_not_in_project` or `claude_repo_no_path`.
#[tauri::command]
pub fn claude_launch_command(
    db: State<'_, Database>,
    launch: State<'_, ClaudeLaunch>,
    mcp: State<'_, McpServer>,
    project_id: i64,
    repo_id: i64,
) -> Result<String, String> {
    let access = mcp.access(project_id, repo_id);
    let conn = db.0.lock().map_err(to_message)?;
    launch.prepare(&conn, project_id, repo_id, access.as_ref())
}

/// Opens a shell in `cwd`. Its output arrives through `on_event`. Returns the session id.
/// Starting the shell can be slow (e.g. the antivirus scanning it): it runs on a blocking
/// thread so the main thread (the UI) is not held.
#[tauri::command]
pub async fn terminal_open(
    app: AppHandle,
    cwd: String,
    cols: u16,
    rows: u16,
    on_event: tauri::ipc::Channel<TerminalEvent>,
) -> Result<u32, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Terminals>().open(Path::new(&cwd), cols, rows, on_event)
    })
    .await
    .map_err(to_message)?
}

#[tauri::command]
pub fn terminal_write(terminals: State<'_, Terminals>, id: u32, data: String) -> Result<(), String> {
    terminals.write(id, &data)
}

#[tauri::command]
pub fn terminal_resize(terminals: State<'_, Terminals>, id: u32, cols: u16, rows: u16) -> Result<(), String> {
    terminals.resize(id, cols, rows)
}

/// Links a terminal to the macro that sends it a command: the branches and issues Claude
/// creates there are linked to that macro (`macro_link.rs`).
#[tauri::command]
pub fn terminal_link(terminals: State<'_, Terminals>, id: u32, macro_id: i64) -> Result<(), String> {
    terminals.link(id, macro_id)
}

#[tauri::command]
pub fn terminal_close(terminals: State<'_, Terminals>, id: u32) {
    terminals.close(id);
}
