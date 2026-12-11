//! SQLite access: connection, migrations and per-entity repositories.

pub mod commands;
pub mod dashboard;
pub mod item_edit;
pub mod item_move;
pub mod macro_merge;
pub mod item_ref;
pub mod github_accounts;
pub mod github_sync;
pub mod items;
pub mod propagation;
pub mod projects;
pub mod repos;
pub mod slug;
pub mod statuses;

use rusqlite::Connection;
use std::path::Path;

/// Ordered migrations. The position + 1 is the schema version (`PRAGMA user_version`).
const MIGRATIONS: &[&str] = &[
    include_str!("../../migrations/001_initial_schema.sql"),
    include_str!("../../migrations/002_repos_path_epics_repo.sql"),
    include_str!("../../migrations/003_repos_belong_to_project.sql"),
    include_str!("../../migrations/004_github_sync.sql"),
    include_str!("../../migrations/005_github_accounts.sql"),
    include_str!("../../migrations/006_faro_statuses.sql"),
    include_str!("../../migrations/007_macro_github_details.sql"),
    include_str!("../../migrations/008_workspace.sql"),
    include_str!("../../migrations/009_commands.sql"),
    include_str!("../../migrations/010_commands_immediately_send.sql"),
];

/// Opens (or creates) the database and applies pending migrations.
pub fn open(path: &Path) -> rusqlite::Result<Connection> {
    let mut conn = Connection::open(path)?;
    configure(&conn)?;
    migrate(&mut conn)?;
    Ok(conn)
}

fn configure(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    // journal_mode returns a row, so it is run as a query.
    conn.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(()))
}

/// Applies the pending migrations with foreign keys off, as SQLite recommends for table
/// rebuilds: dropping the old table must not cascade to the rows that point to it. Each
/// migration checks the foreign keys before committing.
fn migrate(conn: &mut Connection) -> rusqlite::Result<()> {
    let current: usize = conn.query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))? as usize;
    if current >= MIGRATIONS.len() {
        return Ok(());
    }
    // It cannot change inside a transaction.
    conn.execute_batch("PRAGMA foreign_keys = OFF;")?;
    let result = apply_migrations(conn, current);
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    result
}

fn apply_migrations(conn: &mut Connection, current: usize) -> rusqlite::Result<()> {
    for (index, sql) in MIGRATIONS.iter().enumerate().skip(current) {
        let version = index + 1;
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        let broken: bool = tx.prepare("PRAGMA foreign_key_check")?.exists([])?;
        if broken {
            return Err(rusqlite::Error::SqliteFailure(
                rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_CONSTRAINT_FOREIGNKEY),
                Some(format!("migration {version} breaks a foreign key")),
            ));
        }
        tx.execute_batch(&format!("PRAGMA user_version = {version};"))?;
        tx.commit()?;
    }
    Ok(())
}

/// Current Unix timestamp in seconds (all dates are stored as INTEGER).
pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
pub fn open_in_memory() -> Connection {
    let mut conn = Connection::open_in_memory().expect("in-memory db");
    configure(&conn).expect("configure");
    migrate(&mut conn).expect("migrate");
    conn
}
