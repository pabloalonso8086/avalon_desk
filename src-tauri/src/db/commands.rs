//! Data access for the `commands` and `command_types` tables (Settings > Commands).

use rusqlite::{params, Connection, Row};
use serde::{Deserialize, Serialize};

/// Error returned when saving a command with an empty text.
pub const ERROR_COMMAND_REQUIRED: &str = "command_required";
/// Error returned when saving a command with a type that does not exist.
pub const ERROR_COMMAND_TYPE_UNKNOWN: &str = "command_type_unknown";

/// Kind of command (consola, agente). Never translated.
#[derive(Debug, Serialize)]
pub struct CommandType {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct Command {
    pub id: i64,
    pub command_type_id: i64,
    /// Name of its type, for the catalog.
    pub command_type: String,
    pub command: String,
    /// Sent (Enter pressed) as soon as it is picked in the terminal context menu; if
    /// false, only typed, waiting for the user.
    pub immediately_send: bool,
}

/// Data sent by the command form.
#[derive(Debug, Deserialize)]
pub struct CommandInput {
    pub command_type_id: i64,
    pub command: String,
    #[serde(default)]
    pub immediately_send: bool,
}

#[derive(Debug)]
pub enum SaveError {
    CommandRequired,
    TypeUnknown,
    Db(rusqlite::Error),
}

impl From<rusqlite::Error> for SaveError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Db(error)
    }
}

impl std::fmt::Display for SaveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CommandRequired => f.write_str(ERROR_COMMAND_REQUIRED),
            Self::TypeUnknown => f.write_str(ERROR_COMMAND_TYPE_UNKNOWN),
            Self::Db(error) => error.fmt(f),
        }
    }
}

const SELECT: &str = "SELECT c.id, c.command_type_id, t.name, c.command, c.immediately_send \
     FROM commands c JOIN command_types t ON t.id = c.command_type_id";

fn from_row(row: &Row) -> rusqlite::Result<Command> {
    Ok(Command {
        id: row.get(0)?,
        command_type_id: row.get(1)?,
        command_type: row.get(2)?,
        command: row.get(3)?,
        immediately_send: row.get(4)?,
    })
}

/// All command types, in creation order.
pub fn list_types(conn: &Connection) -> rusqlite::Result<Vec<CommandType>> {
    let mut stmt = conn.prepare("SELECT id, name FROM command_types ORDER BY id")?;
    let rows = stmt.query_map([], |row| Ok(CommandType { id: row.get(0)?, name: row.get(1)? }))?;
    rows.collect()
}

/// All commands, by type and then in creation order.
pub fn list(conn: &Connection) -> rusqlite::Result<Vec<Command>> {
    let mut stmt = conn.prepare(&format!("{SELECT} ORDER BY c.command_type_id, c.id"))?;
    let rows = stmt.query_map([], from_row)?;
    rows.collect()
}

fn get(conn: &Connection, id: i64) -> rusqlite::Result<Command> {
    conn.query_row(&format!("{SELECT} WHERE c.id = ?1"), [id], from_row)
}

/// Trims the command and checks that it is not empty and that its type exists.
fn validate(conn: &Connection, input: &CommandInput) -> Result<String, SaveError> {
    let command = input.command.trim().to_string();
    if command.is_empty() {
        return Err(SaveError::CommandRequired);
    }
    let type_exists: bool = conn
        .prepare("SELECT 1 FROM command_types WHERE id = ?1")?
        .exists([input.command_type_id])?;
    if !type_exists {
        return Err(SaveError::TypeUnknown);
    }
    Ok(command)
}

pub fn create(conn: &Connection, input: &CommandInput) -> Result<Command, SaveError> {
    let command = validate(conn, input)?;
    conn.execute(
        "INSERT INTO commands (command_type_id, command, immediately_send) VALUES (?1, ?2, ?3)",
        params![input.command_type_id, command, input.immediately_send],
    )?;
    Ok(get(conn, conn.last_insert_rowid())?)
}

/// Changes the type, text and sending mode of a command. An unknown id fails with `QueryReturnedNoRows`.
pub fn update(conn: &Connection, id: i64, input: &CommandInput) -> Result<Command, SaveError> {
    let command = validate(conn, input)?;
    conn.execute(
        "UPDATE commands SET command_type_id = ?1, command = ?2, immediately_send = ?3 WHERE id = ?4",
        params![input.command_type_id, command, input.immediately_send, id],
    )?;
    Ok(get(conn, id)?)
}

pub fn delete(conn: &Connection, id: i64) -> rusqlite::Result<()> {
    conn.execute("DELETE FROM commands WHERE id = ?1", [id])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    fn type_id(conn: &Connection, name: &str) -> i64 {
        list_types(conn).unwrap().into_iter().find(|t| t.name == name).unwrap().id
    }

    #[test]
    fn seeds_consola_and_agente_types() {
        let conn = open_in_memory();
        let names: Vec<String> = list_types(&conn).unwrap().into_iter().map(|t| t.name).collect();
        assert_eq!(names, ["consola", "agente"]);
    }

    #[test]
    fn seeds_the_claude_code_commands_as_agente() {
        let conn = open_in_memory();
        let seeded: Vec<(String, String)> =
            list(&conn).unwrap().into_iter().map(|c| (c.command_type, c.command)).collect();
        let expected: Vec<(String, String)> = ["/usage", "/context", "/compact", "/status"]
            .into_iter()
            .map(|command| ("agente".to_string(), command.to_string()))
            .collect();
        assert_eq!(seeded, expected);
        assert!(list(&conn).unwrap().iter().all(|command| !command.immediately_send));
    }

    #[test]
    fn creates_updates_and_deletes_a_command() {
        let conn = open_in_memory();
        let console = type_id(&conn, "consola");
        let agent = type_id(&conn, "agente");
        let created = create(&conn, &CommandInput { command_type_id: console, command: "  pnpm dev ".into(), immediately_send: false }).unwrap();
        assert_eq!((created.command.as_str(), created.command_type.as_str()), ("pnpm dev", "consola"));
        assert!(!created.immediately_send);

        let updated = update(&conn, created.id, &CommandInput { command_type_id: agent, command: "claude".into(), immediately_send: true }).unwrap();
        assert_eq!((updated.command.as_str(), updated.command_type.as_str()), ("claude", "agente"));
        assert!(updated.immediately_send);
        assert_eq!(list(&conn).unwrap().len(), 5);

        delete(&conn, created.id).unwrap();
        assert!(list(&conn).unwrap().iter().all(|command| command.id != created.id));
    }

    #[test]
    fn rejects_an_empty_command_or_an_unknown_type() {
        let conn = open_in_memory();
        let console = type_id(&conn, "consola");
        assert!(matches!(
            create(&conn, &CommandInput { command_type_id: console, command: "   ".into(), immediately_send: false }),
            Err(SaveError::CommandRequired)
        ));
        assert!(matches!(
            create(&conn, &CommandInput { command_type_id: -1, command: "ls".into(), immediately_send: false }),
            Err(SaveError::TypeUnknown)
        ));
    }
}
