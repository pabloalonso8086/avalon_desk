//! Data access for the `statuses` table.

use rusqlite::Connection;
use serde::Serialize;

/// Status assigned to new items.
pub const DEFAULT_STATUS: &str = "Triage";

/// Statuses that close an item: `closed_at` is filled when an item reaches one of them.
pub const CLOSING_STATUSES: [&str; 3] = ["Done", "Published", "Canceled"];

#[derive(Debug, Serialize)]
pub struct Status {
    pub id: i64,
    pub name: String,
    pub priority: i64,
    /// Display order: the life cycle of a change.
    pub position: i64,
}

/// All statuses, in display order (`position`).
pub fn list(conn: &Connection) -> rusqlite::Result<Vec<Status>> {
    let mut stmt = conn.prepare("SELECT id, name, priority, position FROM statuses ORDER BY position, id")?;
    let rows = stmt.query_map([], |row| {
        Ok(Status {
            id: row.get(0)?,
            name: row.get(1)?,
            priority: row.get(2)?,
            position: row.get(3)?,
        })
    })?;
    rows.collect()
}

pub fn id_by_name(conn: &Connection, name: &str) -> rusqlite::Result<i64> {
    conn.query_row("SELECT id FROM statuses WHERE name = ?1", [name], |row| row.get(0))
}

pub fn priority(conn: &Connection, status_id: i64) -> rusqlite::Result<i64> {
    conn.query_row("SELECT priority FROM statuses WHERE id = ?1", [status_id], |row| row.get(0))
}

/// Whether the status closes the item (Done, Published or Canceled).
pub fn is_closing(conn: &Connection, status_id: i64) -> rusqlite::Result<bool> {
    let name: String = conn.query_row("SELECT name FROM statuses WHERE id = ?1", [status_id], |row| row.get(0))?;
    Ok(CLOSING_STATUSES.contains(&name.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    #[test]
    fn lists_the_statuses_in_life_cycle_order() {
        let conn = open_in_memory();
        let names: Vec<String> = list(&conn).unwrap().into_iter().map(|status| status.name).collect();
        assert_eq!(
            names,
            [
                "Triage",
                "Backlog",
                "In Progress",
                "Testing",
                "Deploy Requested",
                "Done",
                "Published",
                "Paused",
                "Blocked",
                "Canceled"
            ]
        );
    }

    #[test]
    fn done_published_and_canceled_close_the_item() {
        let conn = open_in_memory();
        for status in list(&conn).unwrap() {
            assert_eq!(
                is_closing(&conn, status.id).unwrap(),
                CLOSING_STATUSES.contains(&status.name.as_str()),
                "{}",
                status.name
            );
        }
        assert!(is_closing(&conn, id_by_name(&conn, "Published").unwrap()).unwrap());
    }

    #[test]
    fn active_work_weighs_more_than_waiting_work() {
        let conn = open_in_memory();
        let weight = |name: &str| priority(&conn, id_by_name(&conn, name).unwrap()).unwrap();
        assert!(weight("In Progress") > weight("Testing"));
        assert!(weight("Testing") > weight("Deploy Requested"));
        assert!(weight("Deploy Requested") > weight("Blocked"));
        assert!(weight("Blocked") > weight("Paused"));
        assert!(weight("Paused") > weight("Backlog"));
        assert!(weight("Backlog") > weight("Triage"));
        assert!(weight("Triage") > weight("Done"));
        assert!(weight("Done") > weight("Published"));
        assert!(weight("Published") > weight("Canceled"));
    }
}
