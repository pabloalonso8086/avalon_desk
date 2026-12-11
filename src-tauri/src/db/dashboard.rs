//! Totals for the Home dashboard.

use rusqlite::Connection;
use serde::Serialize;

/// How many projects, epics and macros there are, closed ones included.
#[derive(Debug, Serialize)]
pub struct DashboardCounts {
    pub projects: i64,
    pub epics: i64,
    pub macros: i64,
}

pub fn counts(conn: &Connection) -> rusqlite::Result<DashboardCounts> {
    conn.query_row(
        "SELECT (SELECT COUNT(*) FROM projects), (SELECT COUNT(*) FROM epics), (SELECT COUNT(*) FROM macros)",
        [],
        |row| Ok(DashboardCounts { projects: row.get(0)?, epics: row.get(1)?, macros: row.get(2)? }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    #[test]
    fn counts_projects_epics_and_macros() {
        let conn = open_in_memory();
        let empty = counts(&conn).unwrap();
        assert_eq!((empty.projects, empty.epics, empty.macros), (0, 0, 0));

        let triage: i64 = conn.query_row("SELECT id FROM statuses WHERE name = 'Triage'", [], |row| row.get(0)).unwrap();
        conn.execute(
            "INSERT INTO projects (name, slug, status_id, created_at, updated_at) VALUES ('P', 'p', ?1, 0, 0)",
            [triage],
        )
        .unwrap();
        let project = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO epics (name, slug, status_id, created_at, updated_at, project_id) VALUES ('E', 'e', ?1, 0, 0, ?2)",
            [triage, project],
        )
        .unwrap();

        let after = counts(&conn).unwrap();
        assert_eq!((after.projects, after.epics, after.macros), (1, 1, 0));
    }
}
