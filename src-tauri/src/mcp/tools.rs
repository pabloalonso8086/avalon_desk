//! Tools of the Avalon MCP server. Each call works inside the scope of its token: the
//! project and the repo of the terminal where Claude Code was launched. Claude can read
//! the workspace and plan work in Avalon (epics and macros in Triage, with the draft of
//! their specs in the notes); a person later turns those macros into Faro changes with
//! "Create change from specs".

use rusqlite::Connection;
use serde_json::{json, Value};

use crate::claude_launch::repo_name;
use crate::db::item_edit::{self, ItemInput};
use crate::db::item_ref::{ItemKind, ItemRef};
use crate::db::projects;
use crate::db::repos;
use crate::db::statuses;
use crate::notes::Notes;

/// Project and repo a token gives access to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scope {
    pub project_id: i64,
    pub repo_id: i64,
}

/// What a tool call returns: data for Claude, and whether Avalon items changed (the views
/// reload them).
pub struct Outcome {
    pub value: Value,
    pub changed: bool,
}

impl Outcome {
    fn read(value: Value) -> Self {
        Self { value, changed: false }
    }

    fn write(value: Value) -> Self {
        Self { value, changed: true }
    }
}

/// Definitions for `tools/list`.
pub fn definitions() -> Value {
    json!([
        {
            "name": "list_workspace",
            "description": "Lists the repositories of the Avalon project of this terminal (its workspace): id, name, URL, role, description, local path and which one is the current repository (the only one you may edit). Use the ids with create_macro.",
            "inputSchema": { "type": "object", "properties": {} },
            "annotations": { "readOnlyHint": true }
        },
        {
            "name": "list_epics",
            "description": "Lists the epics of the Avalon project: id, name, slug and status. An epic groups the macros (one per repository) of a feature.",
            "inputSchema": { "type": "object", "properties": {} },
            "annotations": { "readOnlyHint": true }
        },
        {
            "name": "create_epic",
            "description": "Creates an epic in the Avalon project, in Triage, to group the macros of a feature that spans several repositories. Optional notes (Markdown) describe the feature.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "name": { "type": "string", "description": "Short name of the feature." },
                    "notes": { "type": "string", "description": "Markdown notes of the epic." }
                },
                "required": ["name"]
            }
        },
        {
            "name": "create_macro",
            "description": "Plans work in one repository of the workspace: creates a macro in Triage with the draft of its specs as notes (Markdown). Nothing changes in the repository: a person reviews the macro in Avalon and decides when to turn the notes into a Faro change. Create one macro per repository involved, optionally under an epic.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "name": { "type": "string", "description": "Short name of the change." },
                    "repo_id": { "type": "integer", "description": "Repository of the change (id from list_workspace)." },
                    "epic_id": { "type": "integer", "description": "Epic of the project to put the macro in (id from list_epics or create_epic). Omit it to hang it from the project." },
                    "notes": { "type": "string", "description": "Draft of the specs in Markdown: what to change and why, contracts with other repositories, acceptance criteria." }
                },
                "required": ["name", "repo_id", "notes"]
            }
        },
        {
            "name": "get_macro_notes",
            "description": "Reads the notes (Markdown) of a macro of the project.",
            "inputSchema": {
                "type": "object",
                "properties": { "macro_id": { "type": "integer" } },
                "required": ["macro_id"]
            },
            "annotations": { "readOnlyHint": true }
        },
        {
            "name": "update_macro_notes",
            "description": "Replaces or extends the notes (draft of the specs) of a macro of the project. Only macros still in Triage: the others are already being worked on.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "macro_id": { "type": "integer" },
                    "notes": { "type": "string", "description": "Markdown." },
                    "mode": { "type": "string", "enum": ["replace", "append"], "description": "replace (default) or append to the current notes." }
                },
                "required": ["macro_id", "notes"]
            }
        }
    ])
}

/// Runs a tool. `Err`: a message for Claude (wrong arguments, item of another project…).
pub fn call(conn: &Connection, notes: &Notes, scope: Scope, name: &str, args: &Value) -> Result<Outcome, String> {
    match name {
        "list_workspace" => list_workspace(conn, scope),
        "list_epics" => list_epics(conn, scope),
        "create_epic" => create_epic(conn, notes, scope, args),
        "create_macro" => create_macro(conn, notes, scope, args),
        "get_macro_notes" => get_macro_notes(conn, notes, scope, args),
        "update_macro_notes" => update_macro_notes(conn, notes, scope, args),
        _ => Err(format!("Unknown tool: {name}")),
    }
}

fn list_workspace(conn: &Connection, scope: Scope) -> Result<Outcome, String> {
    let project = projects::get(conn, scope.project_id).map_err(db_error)?;
    let repos = repos::list(conn, scope.project_id).map_err(db_error)?;
    let repos: Vec<Value> = repos
        .iter()
        .map(|repo| {
            let path = repo.path.as_deref().map(str::trim).filter(|path| !path.is_empty());
            json!({
                "id": repo.id,
                "name": repo_name(repo),
                "url": repo.url,
                "role": repo.role,
                "description": repo.description,
                "path": path,
                "cloned": path.is_some(),
                "current": repo.id == scope.repo_id,
            })
        })
        .collect();
    Ok(Outcome::read(json!({
        "project": { "id": project.id, "name": project.name },
        "repos": repos,
    })))
}

fn list_epics(conn: &Connection, scope: Scope) -> Result<Outcome, String> {
    let mut stmt = conn
        .prepare(
            "SELECT e.id, e.name, e.slug, s.name FROM epics e JOIN statuses s ON s.id = e.status_id
             WHERE e.project_id = ?1 ORDER BY e.id",
        )
        .map_err(db_error)?;
    let epics = stmt
        .query_map([scope.project_id], |row| {
            Ok(json!({
                "id": row.get::<_, i64>(0)?,
                "name": row.get::<_, String>(1)?,
                "slug": row.get::<_, String>(2)?,
                "status": row.get::<_, String>(3)?,
            }))
        })
        .map_err(db_error)?
        .collect::<rusqlite::Result<Vec<Value>>>()
        .map_err(db_error)?;
    Ok(Outcome::read(json!({ "epics": epics })))
}

fn create_epic(conn: &Connection, notes: &Notes, scope: Scope, args: &Value) -> Result<Outcome, String> {
    let name = text_arg(args, "name")?;
    let input = new_item(name, None);
    let epic = item_edit::create(conn, ItemKind::Epic, ItemRef::new(ItemKind::Project, scope.project_id), &input)
        .map_err(item_error)?;
    if let Some(text) = optional_text_arg(args, "notes") {
        save_notes(notes, ItemRef::new(ItemKind::Epic, epic.id), text)?;
    }
    Ok(Outcome::write(json!({ "id": epic.id, "name": epic.name, "slug": epic.slug, "status": statuses::DEFAULT_STATUS })))
}

fn create_macro(conn: &Connection, notes: &Notes, scope: Scope, args: &Value) -> Result<Outcome, String> {
    let name = text_arg(args, "name")?;
    let repo_id = int_arg(args, "repo_id")?;
    let text = text_arg(args, "notes")?;
    let parent = match args.get("epic_id").filter(|value| !value.is_null()) {
        Some(_) => {
            let epic_id = int_arg(args, "epic_id")?;
            if !epic_in_project(conn, epic_id, scope.project_id)? {
                return Err(format!("The epic {epic_id} is not in this project. Use list_epics."));
            }
            ItemRef::new(ItemKind::Epic, epic_id)
        }
        None => ItemRef::new(ItemKind::Project, scope.project_id),
    };
    let input = new_item(name, Some(repo_id));
    let created = item_edit::create(conn, ItemKind::Macro, parent, &input).map_err(item_error)?;
    save_notes(notes, ItemRef::new(ItemKind::Macro, created.id), text)?;
    Ok(Outcome::write(json!({
        "id": created.id,
        "name": created.name,
        "slug": created.slug,
        "status": statuses::DEFAULT_STATUS,
        "repo_id": repo_id,
        "epic_id": created.epic_id,
    })))
}

fn get_macro_notes(conn: &Connection, notes: &Notes, scope: Scope, args: &Value) -> Result<Outcome, String> {
    let macro_id = int_arg(args, "macro_id")?;
    project_macro(conn, scope, macro_id)?;
    let text = notes.open(ItemRef::new(ItemKind::Macro, macro_id)).map_err(|e| e.to_string())?;
    Ok(Outcome::read(json!({ "macro_id": macro_id, "notes": text })))
}

fn update_macro_notes(conn: &Connection, notes: &Notes, scope: Scope, args: &Value) -> Result<Outcome, String> {
    let macro_id = int_arg(args, "macro_id")?;
    let text = text_arg(args, "notes")?;
    let status_id = project_macro(conn, scope, macro_id)?;
    let triage = statuses::id_by_name(conn, statuses::DEFAULT_STATUS).map_err(db_error)?;
    if status_id != triage {
        return Err(format!("The macro {macro_id} is no longer in Triage: its notes are not changed from here."));
    }
    let item = ItemRef::new(ItemKind::Macro, macro_id);
    let content = match args.get("mode").and_then(Value::as_str).unwrap_or("replace") {
        "replace" => text.to_string(),
        "append" => {
            let current = notes.open(item).map_err(|e| e.to_string())?;
            if current.trim().is_empty() {
                text.to_string()
            } else {
                format!("{}\n\n{text}", current.trim_end())
            }
        }
        other => return Err(format!("Unknown mode: {other}. Use replace or append.")),
    };
    save_notes(notes, item, &content)?;
    Ok(Outcome::write(json!({ "macro_id": macro_id, "saved": true })))
}

/// A new epic or macro: default status (Triage), slug from the name.
fn new_item(name: &str, repo_id: Option<i64>) -> ItemInput {
    ItemInput {
        name: name.to_string(),
        slug: String::new(),
        status_id: None,
        deadline: None,
        repo_id,
        branch: None,
        issue: None,
    }
}

fn epic_in_project(conn: &Connection, epic_id: i64, project_id: i64) -> Result<bool, String> {
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM epics WHERE id = ?1 AND project_id = ?2)",
        [epic_id, project_id],
        |row| row.get(0),
    )
    .map_err(db_error)
}

/// Checks that the macro is in the project. Returns its status.
fn project_macro(conn: &Connection, scope: Scope, macro_id: i64) -> Result<i64, String> {
    let not_found = || format!("The macro {macro_id} is not in this project.");
    let detail = item_edit::get(conn, ItemRef::new(ItemKind::Macro, macro_id)).map_err(|_| not_found())?;
    if detail.project_id != scope.project_id {
        return Err(not_found());
    }
    Ok(detail.status_id)
}

fn save_notes(notes: &Notes, item: ItemRef, text: &str) -> Result<(), String> {
    notes.save(item, text).map_err(|e| format!("Could not save the notes: {e}"))
}

fn text_arg<'a>(args: &'a Value, name: &str) -> Result<&'a str, String> {
    optional_text_arg(args, name).ok_or_else(|| format!("Missing argument: {name}"))
}

fn optional_text_arg<'a>(args: &'a Value, name: &str) -> Option<&'a str> {
    args.get(name).and_then(Value::as_str).filter(|text| !text.trim().is_empty())
}

fn int_arg(args: &Value, name: &str) -> Result<i64, String> {
    let value = args.get(name).ok_or_else(|| format!("Missing argument: {name}"))?;
    value
        .as_i64()
        .or_else(|| value.as_str().and_then(|text| text.trim().parse().ok()))
        .ok_or_else(|| format!("{name} must be an integer"))
}

fn db_error(error: rusqlite::Error) -> String {
    format!("Database error: {error}")
}

fn item_error(error: item_edit::ItemError) -> String {
    match error {
        item_edit::ItemError::NameRequired => "The name is required.".to_string(),
        item_edit::ItemError::RepoNotInProject => "The repository is not in this project. Use list_workspace.".to_string(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    struct Fixture {
        conn: Connection,
        notes: Notes,
        scope: Scope,
        other_project: i64,
        other_repo: i64,
        dir: std::path::PathBuf,
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    fn fixture(name: &str) -> Fixture {
        let conn = open_in_memory();
        let insert_project = |slug: &str| {
            conn.execute(
                "INSERT INTO projects (name, slug, status_id, created_at, updated_at)
                 VALUES (?1, ?1, (SELECT id FROM statuses WHERE name = 'Triage'), 0, 0)",
                [slug],
            )
            .unwrap();
            conn.last_insert_rowid()
        };
        let project = insert_project("p");
        let other_project = insert_project("q");
        let repo = repos::create(&conn, project, "https://example.com/ui.git", Some("C:\\ui")).unwrap().id;
        let api = repos::create(&conn, other_project, "https://example.com/api.git", None).unwrap().id;
        repos::link(&conn, project, api).unwrap();
        let other_repo = repos::create(&conn, other_project, "https://example.com/x.git", None).unwrap().id;
        let dir = std::env::temp_dir().join(format!("avalon-mcp-{name}-{}", std::process::id()));
        Fixture { conn, notes: Notes::new(dir.clone()), scope: Scope { project_id: project, repo_id: repo }, other_project, other_repo, dir }
    }

    fn run(f: &Fixture, name: &str, args: Value) -> Result<Outcome, String> {
        call(&f.conn, &f.notes, f.scope, name, &args)
    }

    #[test]
    fn lists_the_workspace_with_the_current_repo() {
        let f = fixture("workspace");
        let value = run(&f, "list_workspace", json!({})).unwrap().value;
        let repos = value["repos"].as_array().unwrap();
        assert_eq!(repos.len(), 2);
        let current: Vec<&str> =
            repos.iter().filter(|repo| repo["current"] == true).map(|repo| repo["name"].as_str().unwrap()).collect();
        assert_eq!(current, vec!["ui"]);
        assert!(repos.iter().any(|repo| repo["name"] == "api" && repo["cloned"] == false));
    }

    #[test]
    fn creates_macros_in_triage_with_their_notes() {
        let f = fixture("macro");
        let epic = run(&f, "create_epic", json!({ "name": "Login" })).unwrap();
        assert!(epic.changed);
        let epic_id = epic.value["id"].as_i64().unwrap();
        let api = run(&f, "list_workspace", json!({})).unwrap().value["repos"]
            .as_array()
            .unwrap()
            .iter()
            .find(|repo| repo["name"] == "api")
            .unwrap()["id"]
            .as_i64()
            .unwrap();

        let created =
            run(&f, "create_macro", json!({ "name": "Login endpoint", "repo_id": api, "epic_id": epic_id, "notes": "# Spec" }))
                .unwrap()
                .value;
        let macro_id = created["id"].as_i64().unwrap();
        assert_eq!(created["epic_id"], epic_id);
        let detail = item_edit::get(&f.conn, ItemRef::new(ItemKind::Macro, macro_id)).unwrap();
        assert_eq!(detail.status_id, statuses::id_by_name(&f.conn, "Triage").unwrap());
        assert_eq!(detail.repo_id, Some(api));
        assert_eq!(run(&f, "get_macro_notes", json!({ "macro_id": macro_id })).unwrap().value["notes"], "# Spec");

        run(&f, "update_macro_notes", json!({ "macro_id": macro_id, "notes": "More", "mode": "append" })).unwrap();
        assert_eq!(f.notes.open(ItemRef::new(ItemKind::Macro, macro_id)).unwrap(), "# Spec\n\nMore");
    }

    #[test]
    fn stays_inside_the_project() {
        let f = fixture("scope");
        assert!(run(&f, "create_macro", json!({ "name": "x", "repo_id": f.other_repo, "notes": "n" })).is_err());

        let other_epic = item_edit::create(
            &f.conn,
            ItemKind::Epic,
            ItemRef::new(ItemKind::Project, f.other_project),
            &new_item("other", None),
        )
        .unwrap()
        .id;
        let args = json!({ "name": "x", "repo_id": f.scope.repo_id, "epic_id": other_epic, "notes": "n" });
        assert!(run(&f, "create_macro", args).is_err());

        let foreign = item_edit::create(
            &f.conn,
            ItemKind::Macro,
            ItemRef::new(ItemKind::Project, f.other_project),
            &new_item("foreign", None),
        )
        .unwrap()
        .id;
        assert!(run(&f, "get_macro_notes", json!({ "macro_id": foreign })).is_err());
        assert!(run(&f, "list_epics", json!({})).unwrap().value["epics"].as_array().unwrap().is_empty());
    }

    #[test]
    fn only_changes_notes_of_macros_in_triage() {
        let f = fixture("triage");
        let id = run(&f, "create_macro", json!({ "name": "x", "repo_id": f.scope.repo_id, "notes": "n" })).unwrap().value["id"]
            .as_i64()
            .unwrap();
        f.conn
            .execute("UPDATE macros SET status_id = (SELECT id FROM statuses WHERE name <> 'Triage' LIMIT 1) WHERE id = ?1", [id])
            .unwrap();
        assert!(run(&f, "update_macro_notes", json!({ "macro_id": id, "notes": "changed" })).is_err());
    }
}
