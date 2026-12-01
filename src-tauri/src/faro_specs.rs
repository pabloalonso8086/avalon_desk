//! Faro specs of a macro, read from GitHub (`gh`), for the *Specs* tab of the minion.
//!
//! A macro is a Faro change (one issue, one branch `<type>/<N>-<slug>`). Its artifacts
//! are in `<gestion>/cambios/changes/<slug>/` (or `changes/archive/<slug>/` once
//! archived), where `<gestion>` is `faro/gestion` (current layout) or `gestion` (legacy).
//! They are read from the macro branch if it is on GitHub, otherwise from the default
//! branch.

use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;

use crate::db::github_accounts;
use crate::db::github_sync::{branch_number, issue_number};
use crate::github::{self, RepoName};

/// The macro has no repo, or its repo is not on github.com.
pub const ERROR_NO_GITHUB: &str = "specs_no_github";
/// The repo does not use Faro.
pub const ERROR_NO_FARO: &str = "specs_no_faro";

/// Specs of a macro: the Faro changes found and the ref they were read from.
#[derive(Debug, Clone, Serialize)]
pub struct MacroSpecs {
    pub reference: String,
    pub changes: Vec<SpecChange>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SpecChange {
    pub slug: String,
    pub archived: bool,
    pub files: Vec<SpecFile>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SpecFile {
    /// Path relative to the change folder (`proposal.md`, `specs/auth/spec.md`), or to
    /// the gestion folder for the ADR (`decisions/2026-01-02-x.md`).
    pub path: String,
    pub content: String,
}

/// What the database knows of the macro.
struct MacroRepo {
    repo: RepoName,
    login: Option<String>,
    branch: Option<String>,
    branch_on_github: bool,
    issue: Option<String>,
}

/// Reads the database part (under its lock). The network part is `read`.
pub fn macro_repo(conn: &Connection, macro_id: i64) -> Result<MacroRepoRef, String> {
    let row = conn
        .query_row(
            "SELECT r.id, r.url, m.branch, m.branch_on_github, m.issue
             FROM macros m JOIN repos r ON r.id = m.repo_id WHERE m.id = ?1",
            [macro_id],
            |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, bool>(3)?,
                    row.get::<_, Option<String>>(4)?,
                ))
            },
        )
        .optional()
        .map_err(|e| e.to_string())?;
    let Some((repo_id, url, branch, branch_on_github, issue)) = row else {
        return Err(ERROR_NO_GITHUB.to_string());
    };
    let repo = github::parse_repo_url(&url).ok_or_else(|| ERROR_NO_GITHUB.to_string())?;
    let login = github_accounts::resolve(conn, repo_id, &repo.owner)
        .map_err(|e| e.to_string())?
        .map(|account| account.login);
    Ok(MacroRepoRef(MacroRepo { repo, login, branch, branch_on_github, issue }))
}

/// Opaque result of `macro_repo`, to pass to `read` once the lock is released.
pub struct MacroRepoRef(MacroRepo);

/// Reads the specs from GitHub (network, without the database lock).
pub fn read(target: MacroRepoRef) -> Result<MacroSpecs, String> {
    let target = target.0;
    let login = target.login.as_deref().ok_or_else(|| github::ERROR_NO_ACCOUNT.to_string())?;
    let token = github::account_token(login)?;
    let repo = &target.repo;

    let reference = match target.branch.as_deref().filter(|_| target.branch_on_github) {
        Some(branch) => branch.to_string(),
        None => github::default_branch(&token, repo)?,
    };
    let paths = github::file_paths(&token, repo, &reference)?;
    let gestion = gestion_folder(&paths).ok_or_else(|| ERROR_NO_FARO.to_string())?;

    let number = target
        .issue
        .as_deref()
        .and_then(issue_number)
        .or_else(|| target.branch.as_deref().and_then(branch_number));

    let mut slugs = Vec::new();
    if let Some(number) = number {
        let registry = format!("{gestion}/tareas/{number}.json");
        if paths.contains(&registry) {
            slugs = registry_slugs(&github::file_text(&token, repo, &registry, &reference)?);
        }
    }
    slugs.retain(|slug| change_folder(&paths, gestion, slug).is_some());
    if slugs.is_empty() {
        if let Some(slug) = target.branch.as_deref().and_then(branch_slug) {
            if change_folder(&paths, gestion, slug).is_some() {
                slugs.push(slug.to_string());
            }
        }
    }
    if slugs.is_empty() {
        if let Some(number) = number {
            for slug in change_slugs(&paths, gestion) {
                let proposal = format!("{gestion}/cambios/changes/{slug}/proposal.md");
                if !paths.contains(&proposal) {
                    continue;
                }
                let text = github::file_text(&token, repo, &proposal, &reference)?;
                if frontmatter_value(&text, "issue").and_then(issue_number) == Some(number) {
                    slugs.push(slug);
                }
            }
        }
    }

    let mut changes = Vec::new();
    for slug in slugs {
        let Some((folder, archived)) = change_folder(&paths, gestion, &slug) else {
            continue;
        };
        let mut files = Vec::new();
        let mut decision = None;
        for path in change_files(&paths, &folder) {
            let content = github::file_text(&token, repo, &format!("{folder}/{path}"), &reference)?;
            if path == "proposal.md" {
                decision = frontmatter_value(&content, "decision").map(str::to_string);
            }
            files.push(SpecFile { path, content });
        }
        if let Some(decision) = decision {
            let path = format!("decisions/{decision}");
            let full = format!("{gestion}/{path}");
            if paths.contains(&full) {
                let content = github::file_text(&token, repo, &full, &reference)?;
                files.push(SpecFile { path, content });
            }
        }
        changes.push(SpecChange { slug, archived, files });
    }
    Ok(MacroSpecs { reference, changes })
}

/// Faro gestion folder of the repo at `reference` (`faro/gestion` or `gestion`), asking
/// GitHub for each one. `None`: the repo does not use Faro.
pub fn repo_gestion(token: &str, repo: &RepoName, reference: &str) -> Result<Option<&'static str>, String> {
    for gestion in ["faro/gestion", "gestion"] {
        if github::path_exists(token, repo, &format!("{gestion}/cambios"), reference)? {
            return Ok(Some(gestion));
        }
    }
    Ok(None)
}

/// Whether the Faro change of a branch (`<type>/<N>-<slug>`) is a draft (`borrador`):
/// its spec waits for approval. Read from the branch: first the task registry
/// (`<gestion>/tareas/<N>.json`), then the `estado` of the `proposal.md` of the change
/// named after the branch. Branches without number or without change are not pending.
pub fn spec_pending(token: &str, repo: &RepoName, gestion: &str, branch: &str) -> Result<bool, String> {
    let Some(number) = branch_number(branch) else {
        return Ok(false);
    };
    let registry = format!("{gestion}/tareas/{number}.json");
    if let Some(json) = github::file_text_if_exists(token, repo, &registry, branch)? {
        if let Some(pending) = registry_pending(&json) {
            return Ok(pending);
        }
    }
    let Some(slug) = branch_slug(branch) else {
        return Ok(false);
    };
    let proposal = format!("{gestion}/cambios/changes/{slug}/proposal.md");
    Ok(github::file_text_if_exists(token, repo, &proposal, branch)?.is_some_and(|text| proposal_pending(&text)))
}

/// Whether a task registry has a change in `borrador`. `None` if it lists no changes.
fn registry_pending(json: &str) -> Option<bool> {
    let value = serde_json::from_str::<serde_json::Value>(json).ok()?;
    let states: Vec<&str> = value
        .get("cambios")?
        .as_array()?
        .iter()
        .map(|cambio| cambio.get("estado").and_then(|estado| estado.as_str()).unwrap_or(DRAFT))
        .collect();
    (!states.is_empty()).then(|| states.iter().any(|state| state.eq_ignore_ascii_case(DRAFT)))
}

/// Whether a `proposal.md` is a draft. Without `estado`, Faro takes it as `borrador`.
fn proposal_pending(text: &str) -> bool {
    frontmatter_value(text, "estado").map_or(true, |estado| estado.eq_ignore_ascii_case(DRAFT))
}

/// Faro state of a change whose spec waits for approval.
const DRAFT: &str = "borrador";

/// Faro gestion folder of the repo: `faro/gestion` (current layout) or `gestion`
/// (legacy). `None` if the repo has no Faro changes folder.
fn gestion_folder(paths: &[String]) -> Option<&'static str> {
    ["faro/gestion", "gestion"]
        .into_iter()
        .find(|gestion| {
            let prefix = format!("{gestion}/cambios/");
            paths.iter().any(|path| path.starts_with(&prefix))
        })
}

/// Folder of a change (active first, then archived) and whether it is archived.
fn change_folder(paths: &[String], gestion: &str, slug: &str) -> Option<(String, bool)> {
    [(format!("{gestion}/cambios/changes/{slug}"), false), (format!("{gestion}/cambios/changes/archive/{slug}"), true)]
        .into_iter()
        .find(|(folder, _)| {
            let prefix = format!("{folder}/");
            paths.iter().any(|path| path.starts_with(&prefix))
        })
}

/// Slugs of the active changes (not archived), sorted.
fn change_slugs(paths: &[String], gestion: &str) -> Vec<String> {
    let prefix = format!("{gestion}/cambios/changes/");
    let mut slugs: Vec<String> = paths
        .iter()
        .filter_map(|path| path.strip_prefix(&prefix)?.split_once('/').map(|(slug, _)| slug.to_string()))
        .filter(|slug| slug != "archive")
        .collect();
    slugs.sort();
    slugs.dedup();
    slugs
}

/// Markdown files of a change folder, relative to it, in reading order: `proposal.md`,
/// `design.md`, the spec deltas (`specs/**`), `tasks.md`, then the rest.
fn change_files(paths: &[String], folder: &str) -> Vec<String> {
    let prefix = format!("{folder}/");
    let mut files: Vec<String> = paths
        .iter()
        .filter_map(|path| path.strip_prefix(&prefix))
        .filter(|path| path.to_ascii_lowercase().ends_with(".md"))
        .map(str::to_string)
        .collect();
    files.sort_by(|a, b| (file_rank(a), a).cmp(&(file_rank(b), b)));
    files
}

fn file_rank(path: &str) -> u8 {
    match path {
        "proposal.md" => 0,
        "design.md" => 1,
        _ if path.starts_with("specs/") => 2,
        "tasks.md" => 3,
        _ => 4,
    }
}

/// Slugs of the changes in a Faro task registry (`<gestion>/tareas/<N>.json`).
fn registry_slugs(json: &str) -> Vec<String> {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(json) else {
        return Vec::new();
    };
    value
        .get("cambios")
        .and_then(|cambios| cambios.as_array())
        .map(|cambios| {
            cambios
                .iter()
                .filter_map(|cambio| cambio.get("slug")?.as_str())
                .filter(|slug| !slug.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// Slug of a Faro branch: `<type>/<N>-<slug>` or `<N>-<slug>` → `<slug>`.
fn branch_slug(branch: &str) -> Option<&str> {
    branch_number(branch)?;
    let name = branch.split_once('/').map_or(branch, |(_, rest)| rest);
    name.split_once('-').map(|(_, slug)| slug).filter(|slug| !slug.is_empty())
}

/// Value of a key of the YAML frontmatter (`---` … `---`) of a markdown text, without
/// quotes. Only flat `key: value` lines.
fn frontmatter_value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let mut lines = text.trim_start_matches('\u{feff}').lines();
    if lines.next()?.trim() != "---" {
        return None;
    }
    for line in lines {
        if line.trim() == "---" {
            return None;
        }
        if let Some((name, value)) = line.split_once(':') {
            if name.trim() == key {
                let value = value.trim().trim_matches(|c| c == '"' || c == '\'');
                return (!value.is_empty()).then_some(value);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(list: &[&str]) -> Vec<String> {
        list.iter().map(|path| path.to_string()).collect()
    }

    #[test]
    fn finds_the_gestion_folder_of_each_layout() {
        assert_eq!(gestion_folder(&paths(&["faro/gestion/cambios/specs/a/spec.md"])), Some("faro/gestion"));
        assert_eq!(gestion_folder(&paths(&["gestion/cambios/changes/x/proposal.md"])), Some("gestion"));
        assert_eq!(gestion_folder(&paths(&["src/main.rs", "README.md"])), None);
    }

    #[test]
    fn finds_active_and_archived_changes() {
        let list = paths(&[
            "gestion/cambios/changes/login/proposal.md",
            "gestion/cambios/changes/archive/old/proposal.md",
        ]);
        assert_eq!(change_folder(&list, "gestion", "login"), Some(("gestion/cambios/changes/login".into(), false)));
        assert_eq!(change_folder(&list, "gestion", "old"), Some(("gestion/cambios/changes/archive/old".into(), true)));
        assert_eq!(change_folder(&list, "gestion", "none"), None);
        assert_eq!(change_slugs(&list, "gestion"), vec!["login".to_string()]);
    }

    #[test]
    fn orders_the_files_of_a_change() {
        let list = paths(&[
            "c/x/tasks.md",
            "c/x/notes.md",
            "c/x/specs/b/spec.md",
            "c/x/specs/a/spec.md",
            "c/x/design.md",
            "c/x/proposal.md",
            "c/x/diagram.png",
            "c/xy/proposal.md",
        ]);
        assert_eq!(
            change_files(&list, "c/x"),
            vec!["proposal.md", "design.md", "specs/a/spec.md", "specs/b/spec.md", "tasks.md", "notes.md"]
        );
    }

    #[test]
    fn reads_the_registry_slugs() {
        let json = r#"{"issue": 12, "cambios": [{"slug": "login", "estado": "aprobado"}, {"slug": ""}, {}]}"#;
        assert_eq!(registry_slugs(json), vec!["login".to_string()]);
        assert!(registry_slugs("not json").is_empty());
    }

    #[test]
    fn knows_when_a_spec_waits_for_approval() {
        assert_eq!(registry_pending(r#"{"cambios": [{"slug": "a", "estado": "borrador"}]}"#), Some(true));
        assert_eq!(registry_pending(r#"{"cambios": [{"slug": "a", "estado": "aprobado"}]}"#), Some(false));
        assert_eq!(registry_pending(r#"{"cambios": []}"#), None);
        assert_eq!(registry_pending("not json"), None);
        assert!(proposal_pending("---\nestado: borrador\n---\n"));
        assert!(proposal_pending("---\nissue: 3\n---\n"));
        assert!(!proposal_pending("---\nestado: aprobada\n---\n"));
    }

    #[test]
    fn takes_the_slug_of_a_branch() {
        assert_eq!(branch_slug("feat/12-login-form"), Some("login-form"));
        assert_eq!(branch_slug("12-login"), Some("login"));
        assert_eq!(branch_slug("feat/login"), None);
    }

    #[test]
    fn reads_frontmatter_values() {
        let text = "---\nissue: \"#12\"\ndecision: 2026-01-02-auth.md\n---\n# Title\nissue: 99\n";
        assert_eq!(frontmatter_value(text, "issue"), Some("#12"));
        assert_eq!(frontmatter_value(text, "decision"), Some("2026-01-02-auth.md"));
        assert_eq!(frontmatter_value(text, "other"), None);
        assert_eq!(frontmatter_value("# no frontmatter\nissue: 1", "issue"), None);
    }
}
