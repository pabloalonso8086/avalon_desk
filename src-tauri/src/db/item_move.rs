//! Moves items to another parent from the ToDo (`spec/views.md`): dragging a macro onto
//! an epic or a task onto a macro, or creating an epic from the popup of a macro
//! without epic.
//!
//! Statuses after a move: the new parents are recalculated as if the item had just
//! been created there, and the old parent as if it had lost a child
//! (`propagation::after_child_removed`).

use rusqlite::{params, Connection};

use super::item_edit::{self, ItemDetail, ItemError, ItemInput};
use super::item_ref::{ItemKind, ItemRef};
use super::propagation;

/// Moves a macro (with its tasks) into an epic of the same project. Returns the macro.
pub fn move_macro_to_epic(conn: &Connection, macro_id: i64, epic_id: i64) -> Result<ItemDetail, ItemError> {
    let tx = conn.unchecked_transaction()?;
    move_into(&tx, macro_id, epic_id)?;
    tx.commit()?;
    item_edit::get(conn, ItemRef::new(ItemKind::Macro, macro_id))
}

/// Creates an epic in the project of the macro and moves the macro into it, in one
/// transaction. Returns the new epic.
pub fn create_epic_for_macro(conn: &Connection, macro_id: i64, input: &ItemInput) -> Result<ItemDetail, ItemError> {
    let tx = conn.unchecked_transaction()?;
    let project_id = item_edit::get(&tx, ItemRef::new(ItemKind::Macro, macro_id))?.project_id;
    let epic = item_edit::insert(&tx, ItemKind::Epic, ItemRef::new(ItemKind::Project, project_id), input)?;
    move_into(&tx, macro_id, epic.id)?;
    tx.commit()?;
    item_edit::get(conn, epic)
}

/// Moves a task into a macro of the same project. A task that comes from a GitHub issue
/// only moves to a macro of the same repo (the sync finds it by repo and issue number).
/// Returns the task.
pub fn move_task_to_macro(conn: &Connection, task_id: i64, macro_id: i64) -> Result<ItemDetail, ItemError> {
    let tx = conn.unchecked_transaction()?;
    let task = ItemRef::new(ItemKind::Task, task_id);
    let (old_macro, old_repo, issue): (i64, Option<i64>, Option<i64>) = tx.query_row(
        "SELECT t.macro_id, m.repo_id, t.github_issue FROM tasks t JOIN macros m ON m.id = t.macro_id WHERE t.id = ?1",
        [task_id],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;
    if old_macro != macro_id {
        let target = item_edit::get(&tx, ItemRef::new(ItemKind::Macro, macro_id))?;
        if target.project_id != item_edit::get(&tx, task)?.project_id {
            return Err(ItemError::MoveOtherProject);
        }
        if issue.is_some() && target.repo_id != old_repo {
            return Err(ItemError::MoveOtherRepo);
        }
        tx.execute(
            "UPDATE tasks SET macro_id = ?1, updated_at = ?2 WHERE id = ?3",
            params![macro_id, super::now(), task_id],
        )?;
        propagation::propagate_up(&tx, task)?;
        propagation::after_child_removed(&tx, ItemRef::new(ItemKind::Macro, old_macro))?;
    }
    tx.commit()?;
    item_edit::get(conn, task)
}

fn move_into(conn: &Connection, macro_id: i64, epic_id: i64) -> Result<(), ItemError> {
    let macro_item = ItemRef::new(ItemKind::Macro, macro_id);
    let detail = item_edit::get(conn, macro_item)?;
    if detail.epic_id == Some(epic_id) {
        return Ok(());
    }
    if item_edit::get(conn, ItemRef::new(ItemKind::Epic, epic_id))?.project_id != detail.project_id {
        return Err(ItemError::MoveOtherProject);
    }

    let old_parent = propagation::parent_of(conn, macro_item)?;
    conn.execute(
        "UPDATE macros SET project_id = NULL, epic_id = ?1, updated_at = ?2 WHERE id = ?3",
        params![epic_id, super::now(), macro_id],
    )?;
    propagation::propagate_up(conn, macro_item)?;
    if let Some(parent) = old_parent {
        propagation::after_child_removed(conn, parent)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::db::projects::{self, ProjectInput};
    use crate::db::statuses;

    fn status(conn: &Connection, name: &str) -> i64 {
        statuses::id_by_name(conn, name).unwrap()
    }

    fn project(conn: &Connection, name: &str) -> ItemRef {
        let input = ProjectInput {
            name: name.to_string(),
            slug: String::new(),
            status_id: None,
            deadline: None,
        };
        ItemRef::new(ItemKind::Project, projects::create(conn, &input).unwrap().id)
    }

    fn input(name: &str) -> ItemInput {
        ItemInput {
            name: name.to_string(),
            slug: String::new(),
            status_id: None,
            deadline: None,
            repo_id: None,
            branch: None,
            issue: None,
        }
    }

    fn create(conn: &Connection, kind: ItemKind, parent: ItemRef, name: &str) -> ItemRef {
        ItemRef::new(kind, item_edit::create(conn, kind, parent, &input(name)).unwrap().id)
    }

    fn set(conn: &Connection, item: ItemRef, name: &str) {
        propagation::change_status(conn, item, status(conn, name)).unwrap();
    }

    fn status_name(conn: &Connection, item: ItemRef) -> i64 {
        propagation::status_of(conn, item).unwrap()
    }

    #[test]
    fn moves_a_macro_of_the_project_into_an_epic() {
        let conn = open_in_memory();
        let project = project(&conn, "Project");
        let epic = create(&conn, ItemKind::Epic, project, "epic");
        let macro_item = create(&conn, ItemKind::Macro, project, "macro");
        let task = create(&conn, ItemKind::Task, macro_item, "task");
        set(&conn, macro_item, "In Progress");

        let moved = move_macro_to_epic(&conn, macro_item.id, epic.id).unwrap();
        assert_eq!(moved.epic_id, Some(epic.id));
        assert_eq!(moved.epic_name.as_deref(), Some("epic"));
        // The epic only has that macro: it takes its status.
        assert_eq!(status_name(&conn, epic), status(&conn, "In Progress"));
        // The tasks go with the macro.
        assert_eq!(item_edit::get(&conn, task).unwrap().project_id, project.id);
    }

    #[test]
    fn the_old_epic_is_recalculated() {
        let conn = open_in_memory();
        let project = project(&conn, "Project");
        let old_epic = create(&conn, ItemKind::Epic, project, "old");
        let new_epic = create(&conn, ItemKind::Epic, project, "new");
        let moving = create(&conn, ItemKind::Macro, old_epic, "moving");
        create(&conn, ItemKind::Macro, old_epic, "staying");
        set(&conn, moving, "In Progress");
        assert_eq!(status_name(&conn, old_epic), status(&conn, "In Progress"));

        move_macro_to_epic(&conn, moving.id, new_epic.id).unwrap();
        // Only "staying" (Triage) is left in the old epic.
        assert_eq!(status_name(&conn, old_epic), status(&conn, "Triage"));
        assert_eq!(status_name(&conn, new_epic), status(&conn, "In Progress"));
    }

    #[test]
    fn rejects_an_epic_of_another_project() {
        let conn = open_in_memory();
        let project_a = project(&conn, "A");
        let project_b = project(&conn, "B");
        let macro_item = create(&conn, ItemKind::Macro, project_a, "macro");
        let foreign = create(&conn, ItemKind::Epic, project_b, "epic");
        assert!(matches!(
            move_macro_to_epic(&conn, macro_item.id, foreign.id),
            Err(ItemError::MoveOtherProject)
        ));
    }

    #[test]
    fn moves_a_task_into_another_macro() {
        let conn = open_in_memory();
        let project = project(&conn, "Project");
        let from = create(&conn, ItemKind::Macro, project, "from");
        let to = create(&conn, ItemKind::Macro, project, "to");
        let moving = create(&conn, ItemKind::Task, from, "moving");
        create(&conn, ItemKind::Task, from, "staying");
        set(&conn, moving, "In Progress");
        assert_eq!(status_name(&conn, from), status(&conn, "In Progress"));

        move_task_to_macro(&conn, moving.id, to.id).unwrap();
        let macro_of: i64 = conn
            .query_row("SELECT macro_id FROM tasks WHERE id = ?1", [moving.id], |row| row.get(0))
            .unwrap();
        assert_eq!(macro_of, to.id);
        assert_eq!(status_name(&conn, to), status(&conn, "In Progress"));
        assert_eq!(status_name(&conn, from), status(&conn, "Triage"));
    }

    #[test]
    fn rejects_moving_a_task_to_another_project() {
        let conn = open_in_memory();
        let macro_a = create(&conn, ItemKind::Macro, project(&conn, "A"), "a");
        let macro_b = create(&conn, ItemKind::Macro, project(&conn, "B"), "b");
        let task = create(&conn, ItemKind::Task, macro_a, "task");
        assert!(matches!(
            move_task_to_macro(&conn, task.id, macro_b.id),
            Err(ItemError::MoveOtherProject)
        ));
    }

    #[test]
    fn an_issue_task_only_moves_within_its_repo() {
        let conn = open_in_memory();
        let project = project(&conn, "Project");
        conn.execute("INSERT INTO repos (url, project_id) VALUES ('https://github.com/o/r', ?1)", [project.id])
            .unwrap();
        let repo = conn.last_insert_rowid();
        let from = create(&conn, ItemKind::Macro, project, "from");
        let same_repo = create(&conn, ItemKind::Macro, project, "same");
        let no_repo = create(&conn, ItemKind::Macro, project, "none");
        conn.execute("UPDATE macros SET repo_id = ?1 WHERE id IN (?2, ?3)", params![repo, from.id, same_repo.id])
            .unwrap();
        let task = create(&conn, ItemKind::Task, from, "issue");
        conn.execute("UPDATE tasks SET github_issue = 9 WHERE id = ?1", [task.id]).unwrap();

        assert!(matches!(move_task_to_macro(&conn, task.id, no_repo.id), Err(ItemError::MoveOtherRepo)));
        move_task_to_macro(&conn, task.id, same_repo.id).unwrap();
    }

    #[test]
    fn creates_an_epic_with_the_macro_inside() {
        let conn = open_in_memory();
        let project = project(&conn, "Project");
        let macro_item = create(&conn, ItemKind::Macro, project, "macro");
        set(&conn, macro_item, "In Progress");

        let epic = create_epic_for_macro(&conn, macro_item.id, &input("New epic")).unwrap();
        assert_eq!(epic.project_id, project.id);
        assert_eq!(epic.status_id, status(&conn, "In Progress"));
        assert!(epic.has_children);
        assert_eq!(item_edit::get(&conn, macro_item).unwrap().epic_id, Some(epic.id));
    }
}
