//! Status propagation between items (`spec/data-model.md`, "Propagación de estados").
//!
//! - Down: every lower item takes the new status, whatever its priority.
//! - Up: each upper item is recalculated from its direct children, level by level,
//!   until one does not change.
//! - `closed_at` follows the status of every item that changes: filled on Done or
//!   Canceled (keeping the original date), cleared on any other status.

use rusqlite::{params, Connection};

use super::item_ref::{ItemKind, ItemRef};
use super::statuses;

/// `SET` clause shared by every status change. Params: ?1 status, ?2 now, ?3 closing.
const SET_STATUS: &str = "status_id = ?1, updated_at = ?2,
     closed_at = CASE WHEN ?3 THEN COALESCE(closed_at, ?2) ELSE NULL END";

/// Changes the status of an item, then propagates it down and up.
/// The caller asks for confirmation before, when the item has lower items.
pub fn change_status(conn: &Connection, item: ItemRef, status_id: i64) -> rusqlite::Result<()> {
    let now = super::now();
    let closing = statuses::is_closing(conn, status_id)?;
    set_status(conn, item, status_id, closing, now)?;
    for (table, filter) in descendant_filters(item.kind) {
        conn.execute(
            &format!("UPDATE {table} SET {SET_STATUS} WHERE status_id <> ?1 AND {filter}"),
            params![status_id, now, closing, item.id],
        )?;
    }
    propagate_up(conn, item)
}

/// Recalculates the upper items of `item` after its status changed (or after it was created).
pub fn propagate_up(conn: &Connection, item: ItemRef) -> rusqlite::Result<()> {
    let now = super::now();
    let mut child = item;
    while let Some(parent) = parent_of(conn, child)? {
        let new_status = status_of(conn, child)?;
        let parent_status = status_of(conn, parent)?;
        let children = child_statuses(conn, parent)?;
        let shared = children.first().copied().filter(|first| children.iter().all(|s| s == first));

        // 1. Every direct child has the same status: the parent takes it.
        // 2. If not: it takes the new status only if its own has a lower priority.
        // 3. Otherwise the propagation stops.
        let target = match shared {
            Some(status) => status,
            None if statuses::priority(conn, parent_status)? < statuses::priority(conn, new_status)? => new_status,
            None => return Ok(()),
        };
        if target == parent_status {
            return Ok(());
        }
        set_status(conn, parent, target, statuses::is_closing(conn, target)?, now)?;
        child = parent;
    }
    Ok(())
}

/// Recalculates an item that lost a direct child (a macro moved to another epic): if
/// every remaining child shares a status, it takes it and propagates it up. Otherwise,
/// or without children, it keeps its status.
pub fn after_child_removed(conn: &Connection, item: ItemRef) -> rusqlite::Result<()> {
    let children = child_statuses(conn, item)?;
    let Some(&shared) = children.first() else {
        return Ok(());
    };
    if children.iter().any(|status| *status != shared) || status_of(conn, item)? == shared {
        return Ok(());
    }
    set_status(conn, item, shared, statuses::is_closing(conn, shared)?, super::now())?;
    propagate_up(conn, item)
}

/// Whether the item has lower items (direct children).
pub fn has_children(conn: &Connection, item: ItemRef) -> rusqlite::Result<bool> {
    Ok(!child_statuses(conn, item)?.is_empty())
}

pub(crate) fn status_of(conn: &Connection, item: ItemRef) -> rusqlite::Result<i64> {
    conn.query_row(
        &format!("SELECT status_id FROM {} WHERE id = ?1", item.kind.table()),
        [item.id],
        |row| row.get(0),
    )
}

fn set_status(conn: &Connection, item: ItemRef, status_id: i64, closing: bool, now: i64) -> rusqlite::Result<usize> {
    conn.execute(
        &format!("UPDATE {} SET {SET_STATUS} WHERE status_id <> ?1 AND id = ?4", item.kind.table()),
        params![status_id, now, closing, item.id],
    )
}

/// Tables and filters (item id in ?4) of every lower item of a kind.
fn descendant_filters(kind: ItemKind) -> &'static [(&'static str, &'static str)] {
    match kind {
        ItemKind::Project => &[
            ("epics", "project_id = ?4"),
            ("macros", "(project_id = ?4 OR epic_id IN (SELECT id FROM epics WHERE project_id = ?4))"),
            (
                "tasks",
                "macro_id IN (SELECT id FROM macros
                              WHERE project_id = ?4 OR epic_id IN (SELECT id FROM epics WHERE project_id = ?4))",
            ),
        ],
        ItemKind::Epic => &[
            ("macros", "epic_id = ?4"),
            ("tasks", "macro_id IN (SELECT id FROM macros WHERE epic_id = ?4)"),
        ],
        ItemKind::Macro => &[("tasks", "macro_id = ?4")],
        ItemKind::Task => &[],
    }
}

/// Upper item. The parent of a macro is its epic or, without epic, its project.
pub(crate) fn parent_of(conn: &Connection, item: ItemRef) -> rusqlite::Result<Option<ItemRef>> {
    match item.kind {
        ItemKind::Project => Ok(None),
        ItemKind::Epic => conn
            .query_row("SELECT project_id FROM epics WHERE id = ?1", [item.id], |row| row.get(0))
            .map(|id| Some(ItemRef::new(ItemKind::Project, id))),
        ItemKind::Macro => {
            let (project_id, epic_id): (Option<i64>, Option<i64>) = conn.query_row(
                "SELECT project_id, epic_id FROM macros WHERE id = ?1",
                [item.id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;
            Ok(match (epic_id, project_id) {
                (Some(epic_id), _) => Some(ItemRef::new(ItemKind::Epic, epic_id)),
                (None, Some(project_id)) => Some(ItemRef::new(ItemKind::Project, project_id)),
                (None, None) => None,
            })
        }
        ItemKind::Task => conn
            .query_row("SELECT macro_id FROM tasks WHERE id = ?1", [item.id], |row| row.get(0))
            .map(|id| Some(ItemRef::new(ItemKind::Macro, id))),
    }
}

/// Status of every direct child. The direct children of a project are its epics and
/// its macros without epic.
fn child_statuses(conn: &Connection, item: ItemRef) -> rusqlite::Result<Vec<i64>> {
    let sql = match item.kind {
        ItemKind::Project => {
            "SELECT status_id FROM epics WHERE project_id = ?1
             UNION ALL
             SELECT status_id FROM macros WHERE project_id = ?1"
        }
        ItemKind::Epic => "SELECT status_id FROM macros WHERE epic_id = ?1",
        ItemKind::Macro => "SELECT status_id FROM tasks WHERE macro_id = ?1",
        ItemKind::Task => return Ok(Vec::new()),
    };
    let mut stmt = conn.prepare(sql)?;
    let rows = stmt.query_map([item.id], |row| row.get(0))?;
    rows.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::item_edit::{self, ItemInput};
    use crate::db::open_in_memory;
    use crate::db::projects::{self, ProjectInput};

    fn status(conn: &Connection, name: &str) -> i64 {
        statuses::id_by_name(conn, name).unwrap()
    }

    fn closed_at(conn: &Connection, item: ItemRef) -> Option<i64> {
        conn.query_row(
            &format!("SELECT closed_at FROM {} WHERE id = ?1", item.kind.table()),
            [item.id],
            |row| row.get(0),
        )
        .unwrap()
    }

    fn project(conn: &Connection) -> ItemRef {
        let input = ProjectInput {
            name: "Project".to_string(),
            slug: String::new(),
            status_id: None,
            deadline: None,
        };
        ItemRef::new(ItemKind::Project, projects::create(conn, &input).unwrap().id)
    }

    fn create(conn: &Connection, kind: ItemKind, parent: ItemRef, name: &str) -> ItemRef {
        let input = ItemInput {
            name: name.to_string(),
            slug: String::new(),
            status_id: None,
            deadline: None,
            repo_id: None,
            branch: None,
            issue: None,
        };
        ItemRef::new(kind, item_edit::create(conn, kind, parent, &input).unwrap().id)
    }

    #[test]
    fn a_higher_priority_status_goes_up_to_every_parent() {
        let conn = open_in_memory();
        let project = project(&conn);
        let epic = create(&conn, ItemKind::Epic, project, "epic");
        let macro_item = create(&conn, ItemKind::Macro, epic, "macro");
        let task = create(&conn, ItemKind::Task, macro_item, "task-a");
        let sibling = create(&conn, ItemKind::Task, macro_item, "task-b");

        change_status(&conn, task, status(&conn, "In Progress")).unwrap();

        let in_progress = status(&conn, "In Progress");
        for item in [macro_item, epic, project] {
            assert_eq!(status_of(&conn, item).unwrap(), in_progress);
        }
        assert_eq!(status_of(&conn, sibling).unwrap(), status(&conn, "Triage"));
    }

    #[test]
    fn the_parent_takes_the_status_shared_by_all_its_children() {
        let conn = open_in_memory();
        let project = project(&conn);
        let macro_item = create(&conn, ItemKind::Macro, project, "macro");
        let first = create(&conn, ItemKind::Task, macro_item, "task-a");
        let second = create(&conn, ItemKind::Task, macro_item, "task-b");
        let done = status(&conn, "Done");

        // Mixed children and Done has a lower priority than Triage: the macro does not change.
        change_status(&conn, first, done).unwrap();
        assert_eq!(status_of(&conn, macro_item).unwrap(), status(&conn, "Triage"));
        assert!(closed_at(&conn, first).is_some());

        change_status(&conn, second, done).unwrap();
        assert_eq!(status_of(&conn, macro_item).unwrap(), done);
        assert!(closed_at(&conn, macro_item).is_some());
        assert_eq!(status_of(&conn, project).unwrap(), done);
    }

    #[test]
    fn the_propagation_stops_at_a_parent_with_mixed_children_and_higher_priority() {
        let conn = open_in_memory();
        let project = project(&conn);
        let epic = create(&conn, ItemKind::Epic, project, "epic");
        let macro_item = create(&conn, ItemKind::Macro, epic, "macro");
        let task = create(&conn, ItemKind::Task, macro_item, "task");
        create(&conn, ItemKind::Macro, project, "direct-macro");
        let done = status(&conn, "Done");

        change_status(&conn, task, done).unwrap();

        assert_eq!(status_of(&conn, macro_item).unwrap(), done);
        assert_eq!(status_of(&conn, epic).unwrap(), done);
        assert_eq!(status_of(&conn, project).unwrap(), status(&conn, "Triage"));
        assert_eq!(closed_at(&conn, project), None);
    }

    #[test]
    fn the_status_goes_down_to_every_lower_item() {
        let conn = open_in_memory();
        let project = project(&conn);
        let epic = create(&conn, ItemKind::Epic, project, "epic");
        let macro_item = create(&conn, ItemKind::Macro, epic, "macro");
        let task = create(&conn, ItemKind::Task, macro_item, "task");
        let other_macro = create(&conn, ItemKind::Macro, project, "other-macro");
        let other_task = create(&conn, ItemKind::Task, other_macro, "other-task");
        let canceled = status(&conn, "Canceled");

        change_status(&conn, epic, canceled).unwrap();

        assert_eq!(status_of(&conn, macro_item).unwrap(), canceled);
        assert_eq!(status_of(&conn, task).unwrap(), canceled);
        assert!(closed_at(&conn, task).is_some());
        // Items outside the epic do not change.
        assert_eq!(status_of(&conn, other_task).unwrap(), status(&conn, "Triage"));
    }

    #[test]
    fn a_new_item_reopens_a_closed_parent() {
        let conn = open_in_memory();
        let project = project(&conn);
        let macro_item = create(&conn, ItemKind::Macro, project, "macro");
        change_status(&conn, macro_item, status(&conn, "Done")).unwrap();
        assert_eq!(status_of(&conn, project).unwrap(), status(&conn, "Done"));

        create(&conn, ItemKind::Task, macro_item, "new-task");

        let triage = status(&conn, "Triage");
        assert_eq!(status_of(&conn, macro_item).unwrap(), triage);
        assert_eq!(closed_at(&conn, macro_item), None);
        assert_eq!(status_of(&conn, project).unwrap(), triage);
        assert_eq!(closed_at(&conn, project), None);
    }
}
