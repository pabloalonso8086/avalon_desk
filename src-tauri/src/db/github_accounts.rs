//! Data access for the GitHub accounts (`github_accounts`), the owner rules
//! (`github_owner_rules`) and the account of each repo (`repos.github_account_id`).
//!
//! The account of a repo is, in this order: the one chosen for the repo, the one of the
//! rule of its owner, or the default account. Without any of them the repo is not synced.

use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;

/// Adding an account whose login is already in Avalon.
pub const ERROR_ACCOUNT_EXISTS: &str = "github_account_exists";
/// Adding an account without login.
pub const ERROR_LOGIN_REQUIRED: &str = "github_account_login_required";
/// Saving an owner rule without owner.
pub const ERROR_OWNER_REQUIRED: &str = "github_owner_required";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GithubAccount {
    pub id: i64,
    /// Name shown in Avalon.
    pub label: String,
    /// GitHub user, as known by `gh`.
    pub login: String,
    pub is_default: bool,
}

/// Account used for every repo of an owner (user or organization).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OwnerRule {
    pub owner: String,
    pub account_id: i64,
}

fn account_from_row(row: &rusqlite::Row) -> rusqlite::Result<GithubAccount> {
    Ok(GithubAccount {
        id: row.get(0)?,
        label: row.get(1)?,
        login: row.get(2)?,
        is_default: row.get(3)?,
    })
}

const ACCOUNT_COLUMNS: &str = "a.id, a.label, a.login, a.is_default";

/// Every account, by label.
pub fn list(conn: &Connection) -> rusqlite::Result<Vec<GithubAccount>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {ACCOUNT_COLUMNS} FROM github_accounts a ORDER BY a.label COLLATE NOCASE, a.id"
    ))?;
    let rows = stmt.query_map([], account_from_row)?;
    rows.collect()
}

/// Adds an account. The first one becomes the default. An empty label takes the login.
pub fn create(conn: &Connection, label: &str, login: &str) -> Result<GithubAccount, String> {
    let login = login.trim();
    if login.is_empty() {
        return Err(ERROR_LOGIN_REQUIRED.to_string());
    }
    let label = match label.trim() {
        "" => login,
        label => label,
    };
    let exists: bool = conn
        .query_row("SELECT EXISTS(SELECT 1 FROM github_accounts WHERE login = ?1)", [login], |row| row.get(0))
        .map_err(|e| e.to_string())?;
    if exists {
        return Err(ERROR_ACCOUNT_EXISTS.to_string());
    }
    let has_default: bool = conn
        .query_row("SELECT EXISTS(SELECT 1 FROM github_accounts WHERE is_default = 1)", [], |row| row.get(0))
        .map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO github_accounts (label, login, is_default) VALUES (?1, ?2, ?3)",
        rusqlite::params![label, login, !has_default],
    )
    .map_err(|e| e.to_string())?;
    Ok(GithubAccount {
        id: conn.last_insert_rowid(),
        label: label.to_string(),
        login: login.to_string(),
        is_default: !has_default,
    })
}

/// Removes an account from Avalon (not from `gh`). Its owner rules go with it and its
/// repos go back to the rule or the default account.
pub fn delete(conn: &Connection, id: i64) -> rusqlite::Result<()> {
    conn.execute("DELETE FROM github_accounts WHERE id = ?1", [id])?;
    Ok(())
}

/// Makes this account the only default one.
pub fn set_default(conn: &mut Connection, id: i64) -> rusqlite::Result<()> {
    let tx = conn.transaction()?;
    tx.execute("UPDATE github_accounts SET is_default = 0 WHERE is_default = 1", [])?;
    tx.execute("UPDATE github_accounts SET is_default = 1 WHERE id = ?1", [id])?;
    tx.commit()
}

/// Every owner rule, by owner.
pub fn list_owner_rules(conn: &Connection) -> rusqlite::Result<Vec<OwnerRule>> {
    let mut stmt = conn.prepare("SELECT owner, account_id FROM github_owner_rules ORDER BY owner COLLATE NOCASE")?;
    let rows = stmt.query_map([], |row| {
        Ok(OwnerRule {
            owner: row.get(0)?,
            account_id: row.get(1)?,
        })
    })?;
    rows.collect()
}

/// Creates or replaces the rule of an owner.
pub fn set_owner_rule(conn: &Connection, owner: &str, account_id: i64) -> Result<OwnerRule, String> {
    let owner = owner.trim();
    if owner.is_empty() {
        return Err(ERROR_OWNER_REQUIRED.to_string());
    }
    conn.execute(
        "INSERT INTO github_owner_rules (owner, account_id) VALUES (?1, ?2)
         ON CONFLICT (owner) DO UPDATE SET account_id = excluded.account_id",
        rusqlite::params![owner, account_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(OwnerRule {
        owner: owner.to_string(),
        account_id,
    })
}

pub fn delete_owner_rule(conn: &Connection, owner: &str) -> rusqlite::Result<()> {
    conn.execute("DELETE FROM github_owner_rules WHERE owner = ?1", [owner])?;
    Ok(())
}

/// Chooses the account of a repo (`None`: the owner rule or the default account).
pub fn set_repo_account(conn: &Connection, repo_id: i64, account_id: Option<i64>) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE repos SET github_account_id = ?1 WHERE id = ?2",
        rusqlite::params![account_id, repo_id],
    )?;
    Ok(())
}

/// Account that synchronizes a repo of `owner`: the repo's own, the owner rule or the
/// default account. `None` if there is none.
pub fn resolve(conn: &Connection, repo_id: i64, owner: &str) -> rusqlite::Result<Option<GithubAccount>> {
    let own = conn
        .query_row(
            &format!(
                "SELECT {ACCOUNT_COLUMNS} FROM repos r JOIN github_accounts a ON a.id = r.github_account_id
                 WHERE r.id = ?1"
            ),
            [repo_id],
            account_from_row,
        )
        .optional()?;
    if own.is_some() {
        return Ok(own);
    }
    let by_owner = conn
        .query_row(
            &format!(
                "SELECT {ACCOUNT_COLUMNS} FROM github_owner_rules o JOIN github_accounts a ON a.id = o.account_id
                 WHERE o.owner = ?1"
            ),
            [owner],
            account_from_row,
        )
        .optional()?;
    if by_owner.is_some() {
        return Ok(by_owner);
    }
    conn.query_row(
        &format!("SELECT {ACCOUNT_COLUMNS} FROM github_accounts a WHERE a.is_default = 1"),
        [],
        account_from_row,
    )
    .optional()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{open_in_memory, repos};

    fn insert_repo(conn: &Connection, url: &str) -> i64 {
        conn.execute(
            "INSERT INTO projects (name, slug, status_id, created_at, updated_at)
             VALUES (?1, ?1, (SELECT id FROM statuses WHERE name = 'Triage'), 0, 0)",
            [url],
        )
        .unwrap();
        repos::create(conn, conn.last_insert_rowid(), url, None).unwrap().id
    }

    #[test]
    fn the_first_account_is_the_default_and_logins_are_unique() {
        let conn = open_in_memory();
        let first = create(&conn, "", "Alice").unwrap();
        assert!(first.is_default);
        assert_eq!(first.label, "Alice");
        let second = create(&conn, "Work", "bob").unwrap();
        assert!(!second.is_default);
        assert_eq!(create(&conn, "x", "alice").unwrap_err(), ERROR_ACCOUNT_EXISTS);
        assert_eq!(create(&conn, "x", "  ").unwrap_err(), ERROR_LOGIN_REQUIRED);
    }

    #[test]
    fn only_one_default() {
        let mut conn = open_in_memory();
        let a = create(&conn, "", "a").unwrap();
        let b = create(&conn, "", "b").unwrap();
        set_default(&mut conn, b.id).unwrap();
        let defaults: Vec<i64> = list(&conn).unwrap().into_iter().filter(|x| x.is_default).map(|x| x.id).collect();
        assert_eq!(defaults, vec![b.id]);
        assert_ne!(a.id, b.id);
    }

    #[test]
    fn resolves_repo_then_owner_then_default() {
        let conn = open_in_memory();
        let repo = insert_repo(&conn, "https://github.com/org/r.git");
        assert_eq!(resolve(&conn, repo, "org").unwrap(), None);

        let default = create(&conn, "", "default").unwrap();
        assert_eq!(resolve(&conn, repo, "org").unwrap().unwrap().id, default.id);

        let by_owner = create(&conn, "", "org-user").unwrap();
        set_owner_rule(&conn, "ORG", by_owner.id).unwrap();
        assert_eq!(resolve(&conn, repo, "org").unwrap().unwrap().id, by_owner.id);

        let own = create(&conn, "", "own").unwrap();
        set_repo_account(&conn, repo, Some(own.id)).unwrap();
        assert_eq!(resolve(&conn, repo, "org").unwrap().unwrap().id, own.id);

        // Removing the account of the repo falls back to the owner rule.
        delete(&conn, own.id).unwrap();
        assert_eq!(resolve(&conn, repo, "org").unwrap().unwrap().id, by_owner.id);
        // Removing the account of the rule removes the rule.
        delete(&conn, by_owner.id).unwrap();
        assert!(list_owner_rules(&conn).unwrap().is_empty());
        assert_eq!(resolve(&conn, repo, "org").unwrap().unwrap().id, default.id);
    }

    #[test]
    fn owner_rules_are_replaced() {
        let conn = open_in_memory();
        let a = create(&conn, "", "a").unwrap();
        let b = create(&conn, "", "b").unwrap();
        set_owner_rule(&conn, "org", a.id).unwrap();
        set_owner_rule(&conn, "org", b.id).unwrap();
        assert_eq!(list_owner_rules(&conn).unwrap(), vec![OwnerRule { owner: "org".into(), account_id: b.id }]);
        assert_eq!(set_owner_rule(&conn, " ", a.id).unwrap_err(), ERROR_OWNER_REQUIRED);
        delete_owner_rule(&conn, "org").unwrap();
        assert!(list_owner_rules(&conn).unwrap().is_empty());
    }
}
