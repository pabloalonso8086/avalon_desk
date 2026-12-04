//! Launch of Claude Code with the workspace of the project (option "claude" of the
//! terminal menu).
//!
//! For each project and repo, Avalon writes in `workspaces/<project_id>-<repo_id>/`:
//! - `WORKSPACE.md`: the map of the workspace (every repo of the project, with its path,
//!   role, description and where its Faro specs and ADRs are).
//! - `settings.json`: extra Claude Code settings. The other repos (and this folder, to read
//!   the map) are added as working directories, and editing them is denied: only the repo
//!   of the terminal can be modified.
//! - `mcp.json`: the Avalon MCP server (`mcp/`) with the token of this project and repo, so
//!   Claude can plan changes in the other repos as macros in Triage.
//!
//! The files are rewritten on every launch, so they follow the current repos. The command
//! line typed in the terminal (`command_line`) only passes these files, so it stays short
//! and needs no script (PowerShell does not run `.ps1` files by default).

use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use serde_json::json;

use crate::db::projects;
use crate::db::repos::{self, Repo};
use crate::mcp::McpAccess;

/// Error returned when the repo is not in the workspace of the project.
pub const ERROR_REPO_NOT_IN_PROJECT: &str = "claude_repo_not_in_project";
/// Error returned when the repo of the terminal has no local folder.
pub const ERROR_REPO_NO_PATH: &str = "claude_repo_no_path";

const MAP_FILE: &str = "WORKSPACE.md";
const SETTINGS_FILE: &str = "settings.json";
const MCP_FILE: &str = "mcp.json";

/// Tools of the Avalon MCP that only read: Claude Code runs them without asking. The ones
/// that create or change items still ask for permission.
const MCP_READ_TOOLS: &[&str] =
    &["mcp__avalon__list_workspace", "mcp__avalon__list_epics", "mcp__avalon__get_macro_notes"];

/// Folder of the generated files (`workspaces/` next to the executable).
pub struct ClaudeLaunch {
    dir: PathBuf,
}

impl ClaudeLaunch {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    /// Writes the files of the workspace for the terminal of `repo_id` in `project_id`
    /// and returns the command line that launches Claude Code with them.
    /// `mcp`: access to the Avalon MCP server (`None` if it is not listening; Claude Code
    /// is then launched without it).
    pub fn prepare(
        &self,
        conn: &Connection,
        project_id: i64,
        repo_id: i64,
        mcp: Option<&McpAccess>,
    ) -> Result<String, String> {
        let project = projects::get(conn, project_id).map_err(|e| e.to_string())?;
        let repos = repos::list(conn, project_id).map_err(|e| e.to_string())?;
        let current = repos
            .iter()
            .find(|repo| repo.id == repo_id)
            .ok_or_else(|| ERROR_REPO_NOT_IN_PROJECT.to_string())?;
        if current.path.as_deref().is_none_or(|path| path.trim().is_empty()) {
            return Err(ERROR_REPO_NO_PATH.to_string());
        }

        let dir = self.dir.join(format!("{project_id}-{repo_id}"));
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let dir = absolute(&dir);
        let map_path = dir.join(MAP_FILE);
        let settings_path = dir.join(SETTINGS_FILE);

        let others: Vec<&Repo> = repos.iter().filter(|repo| repo.id != repo_id).collect();
        let entries: Vec<MapEntry> = repos
            .iter()
            .map(|repo| MapEntry {
                name: repo_name(repo),
                path: repo.path.clone().filter(|path| !path.trim().is_empty()),
                role: repo.role.clone(),
                description: repo.description.clone(),
                faro: repo.path.as_deref().and_then(|path| faro_folder(Path::new(path))),
                current: repo.id == repo_id,
            })
            .collect();
        fs::write(&map_path, render_map(&project.name, &entries)).map_err(|e| e.to_string())?;

        let other_paths: Vec<String> = others
            .iter()
            .filter_map(|repo| repo.path.as_deref())
            .map(str::trim)
            .filter(|path| !path.is_empty())
            .map(str::to_string)
            .collect();
        let settings = settings_json(&other_paths, &dir.to_string_lossy(), mcp.is_some());
        let text = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
        fs::write(&settings_path, text).map_err(|e| e.to_string())?;

        let mcp_path = dir.join(MCP_FILE);
        let mcp_path = match mcp {
            Some(access) => {
                let text = serde_json::to_string_pretty(&mcp_json(access)).map_err(|e| e.to_string())?;
                fs::write(&mcp_path, text).map_err(|e| e.to_string())?;
                Some(mcp_path.to_string_lossy().into_owned())
            }
            None => {
                // A file of an earlier launch would point to a port that no longer answers.
                let _ = fs::remove_file(&mcp_path);
                None
            }
        };

        Ok(command_line(&settings_path.to_string_lossy(), &map_path.to_string_lossy(), mcp_path.as_deref()))
    }
}

/// Absolute path, without the `\\?\` prefix that `canonicalize` adds on Windows.
fn absolute(path: &Path) -> PathBuf {
    match fs::canonicalize(path) {
        Ok(full) => {
            let text = full.to_string_lossy();
            match text.strip_prefix(r"\\?\") {
                Some(rest) if !rest.starts_with("UNC\\") => PathBuf::from(rest),
                _ => full,
            }
        }
        Err(_) => path.to_path_buf(),
    }
}

/// Name of the repo: the last part of its URL without `.git` or, if empty, its folder.
pub(crate) fn repo_name(repo: &Repo) -> String {
    let from_url = last_segment(&repo.url).trim_end_matches(".git").to_string();
    if !from_url.is_empty() {
        return from_url;
    }
    repo.path.as_deref().map(last_segment).unwrap_or_default().to_string()
}

fn last_segment(text: &str) -> &str {
    text.trim().trim_end_matches(['/', '\\']).rsplit(['/', '\\', ':']).next().unwrap_or("")
}

/// Faro management folder of a local repo: `faro/gestion` (current layout) or `gestion`
/// (legacy layout), as in spec/data-model.md "Integración con Faro". `None`: no Faro.
fn faro_folder(path: &Path) -> Option<&'static str> {
    if path.join("faro").join("ESTADO.md").is_file() {
        Some("faro/gestion")
    } else if path.join("ESTADO.md").is_file() && path.join("gestion").is_dir() {
        Some("gestion")
    } else {
        None
    }
}

/// A repo as the map shows it.
struct MapEntry {
    name: String,
    path: Option<String>,
    role: Option<String>,
    description: Option<String>,
    faro: Option<&'static str>,
    current: bool,
}

/// Map of the workspace, for Claude Code. In Spanish, like the Faro commands: it is an
/// instruction for Claude, not UI text.
fn render_map(project_name: &str, entries: &[MapEntry]) -> String {
    let mut text = format!(
        "# Workspace del proyecto {project_name}\n\n\
         Generado por Avalon al lanzar Claude Code. No lo edites: se reescribe en cada lanzamiento.\n\n\
         ## Reglas\n\n"
    );
    if let Some(current) = entries.iter().find(|entry| entry.current) {
        text.push_str(&format!(
            "- Trabajas en el repositorio **{}**. Es el único que puedes modificar.\n",
            current.name
        ));
    }
    text.push_str(
        "- Los demás repositorios son de solo consulta. Léelos para comprobar contratos \
         (peticiones a la API, componentes, specs, ADR, tests) y validar que tu trabajo es viable. \
         No los modifiques de ninguna forma, tampoco con comandos (git, scripts, generadores…).\n\
         - Si el trabajo necesita cambios en otro repositorio, dilo: se harán como otro cambio en ese repositorio.\n\
         - Consulta solo lo necesario: busca primero en los puntos que indica cada repositorio.\n\n\
         ## Repositorios\n",
    );
    for entry in entries {
        let marker = if entry.current { " (actual, editable)" } else { " (solo consulta)" };
        text.push_str(&format!("\n### {}{marker}\n\n", entry.name));
        match &entry.path {
            Some(path) => text.push_str(&format!("- Ruta: `{path}`\n")),
            None => text.push_str("- No está clonado en local: no se puede consultar.\n"),
        }
        if let Some(role) = &entry.role {
            text.push_str(&format!("- Rol: {role}\n"));
        }
        if let Some(description) = &entry.description {
            text.push_str(&format!("- Descripción: {}\n", description.replace('\n', " ")));
        }
        if let Some(faro) = entry.faro {
            text.push_str(&format!(
                "- Faro: cambios y specs en `{faro}/cambios/changes/`, ADR en `{faro}/decisions/`\n"
            ));
        }
    }
    text
}

/// Settings passed with `--settings`: the other repos and the folder of the map as working
/// directories, and editing the other repos denied.
/// With `mcp`, the read-only tools of the Avalon MCP are allowed.
fn settings_json(other_paths: &[String], map_dir: &str, mcp: bool) -> serde_json::Value {
    let mut directories: Vec<String> = other_paths.to_vec();
    directories.push(map_dir.to_string());
    let deny: Vec<String> = other_paths.iter().map(|path| format!("Edit({}/**)", rule_path(path))).collect();
    let mut settings = json!({
        "permissions": {
            "additionalDirectories": directories,
            "deny": deny,
        }
    });
    if mcp {
        settings["permissions"]["allow"] = json!(MCP_READ_TOOLS);
    }
    settings
}

/// Configuration passed with `--mcp-config`: the Avalon server with the token of the launch.
fn mcp_json(access: &McpAccess) -> serde_json::Value {
    json!({
        "mcpServers": {
            "avalon": {
                "type": "http",
                "url": access.url,
                "headers": { "Authorization": format!("Bearer {}", access.token) },
            }
        }
    })
}

/// Absolute path in the form of the Claude Code permission rules: `//` and the path with
/// `/`; on Windows the drive goes in lowercase (`C:\code\api` → `//c/code/api`).
fn rule_path(path: &str) -> String {
    let slashed = path.trim().replace('\\', "/");
    let slashed = slashed.trim_end_matches('/');
    let bytes = slashed.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        let drive = (bytes[0] as char).to_ascii_lowercase();
        let rest = slashed[2..].trim_start_matches('/');
        format!("//{drive}/{rest}")
    } else {
        format!("/{}", if slashed.starts_with('/') { slashed.to_string() } else { format!("/{slashed}") })
    }
}

/// Text inside single quotes for PowerShell (a `'` is doubled).
fn ps_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

/// Command typed in the terminal. The prompt is one line without double quotes, so it
/// reaches Claude Code intact from PowerShell.
fn command_line(settings_path: &str, map_path: &str, mcp_path: Option<&str>) -> String {
    let mut prompt = format!(
        "Trabajas en un workspace de Avalon con varios repositorios. Antes de consultar otro repositorio, \
         lee el mapa del workspace en {map_path} y sigue sus reglas: solo puedes modificar el repositorio actual."
    );
    let mut line = format!("claude --settings {}", ps_quote(settings_path));
    if let Some(mcp_path) = mcp_path {
        prompt.push_str(
            " Si el trabajo necesita cambios en otros repositorios, planifícalos con el MCP de Avalon: \
             una macro en Triage por repositorio, con el borrador de sus specs en las notas.",
        );
        line.push_str(&format!(" --mcp-config {}", ps_quote(mcp_path)));
    }
    format!("{line} --append-system-prompt {}", ps_quote(&prompt))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, path: Option<&str>, current: bool) -> MapEntry {
        MapEntry {
            name: name.to_string(),
            path: path.map(str::to_string),
            role: None,
            description: None,
            faro: None,
            current,
        }
    }

    #[test]
    fn rule_paths_use_the_form_of_claude_code() {
        assert_eq!(rule_path(r"C:\code\api"), "//c/code/api");
        assert_eq!(rule_path(r"D:\Codigo Fuente\api\"), "//d/Codigo Fuente/api");
        assert_eq!(rule_path("/home/me/api/"), "//home/me/api");
    }

    #[test]
    fn quotes_for_powershell() {
        assert_eq!(ps_quote(r"C:\it's"), r"'C:\it''s'");
    }

    #[test]
    fn the_command_has_no_double_quotes_nor_new_lines() {
        let line = command_line(r"C:\a b\settings.json", r"C:\a b\WORKSPACE.md", None);
        assert!(line.starts_with(r"claude --settings 'C:\a b\settings.json' --append-system-prompt '"));
        assert!(line.contains(r"C:\a b\WORKSPACE.md"));
        assert!(!line.contains('"') && !line.contains('\n'));
        assert!(!line.contains("--mcp-config"));
    }

    #[test]
    fn the_command_passes_the_mcp_config_when_there_is_one() {
        let line = command_line(r"C:\w\settings.json", r"C:\w\WORKSPACE.md", Some(r"C:\w\mcp.json"));
        assert!(line.starts_with(r"claude --settings 'C:\w\settings.json' --mcp-config 'C:\w\mcp.json' --append-system-prompt '"));
        assert!(line.contains("MCP de Avalon"));
        assert!(!line.contains('"') && !line.contains('\n'));
    }

    #[test]
    fn settings_deny_editing_only_the_other_repos() {
        let settings = settings_json(&[r"C:\code\api".to_string()], r"C:\avalon\workspaces\1-2", false);
        assert_eq!(settings["permissions"]["additionalDirectories"], json!([r"C:\code\api", r"C:\avalon\workspaces\1-2"]));
        assert_eq!(settings["permissions"]["deny"], json!(["Edit(//c/code/api/**)"]));
        assert!(settings["permissions"].get("allow").is_none());
    }

    #[test]
    fn settings_allow_only_the_read_tools_of_the_mcp() {
        let settings = settings_json(&[], r"C:\w", true);
        let allow = settings["permissions"]["allow"].as_array().unwrap();
        assert!(allow.contains(&json!("mcp__avalon__list_workspace")));
        assert!(!allow.contains(&json!("mcp__avalon__create_macro")));
    }

    #[test]
    fn the_mcp_config_has_the_token() {
        let access = McpAccess { url: "http://127.0.0.1:4000/mcp".to_string(), token: "abc".to_string() };
        let config = mcp_json(&access);
        assert_eq!(config["mcpServers"]["avalon"]["type"], "http");
        assert_eq!(config["mcpServers"]["avalon"]["headers"]["Authorization"], "Bearer abc");
    }

    #[test]
    fn the_map_marks_the_current_repo_and_the_ones_not_cloned() {
        let mut api = entry("api", Some(r"C:\code\api"), false);
        api.role = Some("api".to_string());
        api.description = Some("REST\nAPI".to_string());
        api.faro = Some("faro/gestion");
        let map = render_map("Shop", &[entry("web", Some(r"C:\code\web"), true), api, entry("docs", None, false)]);
        assert!(map.contains("**web**"));
        assert!(map.contains("### web (actual, editable)"));
        assert!(map.contains("### api (solo consulta)"));
        assert!(map.contains("- Descripción: REST API"));
        assert!(map.contains("`faro/gestion/decisions/`"));
        assert!(map.contains("### docs (solo consulta)\n\n- No está clonado en local"));
    }

    #[test]
    fn names_repos_by_url_or_folder() {
        let mut repo = Repo {
            id: 1,
            url: "git@github.com:org/api.git".to_string(),
            path: Some(r"C:\code\other".to_string()),
            github_account_id: None,
            project_id: 1,
            role: None,
            description: None,
        };
        assert_eq!(repo_name(&repo), "api");
        repo.url = String::new();
        assert_eq!(repo_name(&repo), "other");
    }
}
