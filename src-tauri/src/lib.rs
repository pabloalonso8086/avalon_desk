mod agent_state;
mod claude_hooks;
mod claude_launch;
mod commands;
mod db;
mod explorer;
mod explorer_watch;
mod faro_specs;
mod git;
mod github;
mod github_sync;
mod gitlab;
mod keep_awake;
mod macro_link;
mod mcp;
mod notes;
mod paths;
mod settings;
mod terminal;

use std::sync::Mutex;

use tauri::{Manager, WindowEvent};

use claude_launch::ClaudeLaunch;
use commands::Database;
use explorer_watch::ExplorerWatchers;
use github_sync::GithubSync;
use mcp::McpServer;
use notes::Notes;
use paths::AppPaths;
use settings::Settings;
use terminal::Terminals;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let paths = AppPaths::resolve().expect("could not create the data folders next to the executable");
    let conn = db::open(&paths.database_file()).expect("could not open the database");
    let settings = Settings::load(paths.settings_file()).expect("could not load settings.json");
    let agents_dir = paths.agents_dir.clone();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Database(Mutex::new(conn)))
        .manage(settings)
        .manage(Notes::new(paths.notes_dir.clone()))
        .manage(Terminals::new(paths.agents_dir.clone()))
        .manage(ClaudeLaunch::new(paths.workspaces_dir.clone()))
        .manage(ExplorerWatchers::default())
        .manage(GithubSync::default())
        .manage(McpServer::default())
        .on_window_event(|window, event| {
            if let WindowEvent::Focused(focused) = event {
                window.state::<Terminals>().set_focused(*focused);
            }
        })
        .setup(move |app| {
            github_sync::start_background(app.handle().clone());
            claude_hooks::install();
            agent_state::start(app.handle().clone(), agents_dir);
            mcp::start(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_projects,
            commands::list_project_catalog,
            commands::get_project,
            commands::create_project,
            commands::update_project,
            commands::get_project_tree,
            commands::list_statuses,
            commands::update_status_description,
            commands::get_dashboard_counts,
            commands::list_command_types,
            commands::list_commands,
            commands::create_command,
            commands::update_command,
            commands::delete_command,
            commands::list_repos,
            commands::create_repo,
            commands::update_repo_path,
            commands::list_linkable_repos,
            commands::link_repo,
            commands::unlink_repo,
            commands::update_repo_details,
            commands::path_exists,
            commands::get_settings,
            commands::set_sidebar_width,
            commands::set_theme,
            commands::set_hide_main_branches,
            commands::list_dir,
            commands::explorer_watch,
            commands::explorer_unwatch,
            commands::set_main_view_panels,
            commands::get_item,
            commands::create_item,
            commands::update_item,
            commands::move_macro_to_epic,
            commands::move_task_to_macro,
            commands::create_epic_for_macro,
            commands::list_branches,
            commands::current_branch,
            commands::github_sync,
            commands::github_sync_state,
            commands::macro_specs,
            commands::list_github_accounts,
            commands::list_gh_logins,
            commands::open_gh_login,
            commands::add_github_account,
            commands::remove_github_account,
            commands::set_default_github_account,
            commands::verify_github_account,
            commands::list_github_owner_rules,
            commands::set_github_owner_rule,
            commands::delete_github_owner_rule,
            commands::set_repo_github_account,
            commands::detect_repo_github_account,
            commands::open_note,
            commands::save_note,
            commands::note_path,
            commands::terminal_open,
            commands::terminal_write,
            commands::terminal_resize,
            commands::terminal_link,
            commands::terminal_close,
            commands::claude_launch_command
        ])
        .run(tauri::generate_context!())
        .expect("error while running the Tauri application");
}
