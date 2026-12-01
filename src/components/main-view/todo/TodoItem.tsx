import { useState } from "react";
import type { DragEvent, KeyboardEvent } from "react";
import type { TodoNode } from "~/lib/api/items";
import { isDraggable, useTodoDrag } from "./TodoDragProvider";
import { TodoItemGithub } from "./TodoItemGithub";
import { TodoItemRepo } from "./TodoItemRepo";
import { TodoItemStatus } from "./TodoItemStatus";
import { TodoItemToggle } from "./TodoItemToggle";
import { TodoItemType } from "./TodoItemType";
import { TodoList } from "./TodoList";

/**
 * One epic, macro or task, with its lower items nested below. Its row has up to three
 * lines: toggle, type and name on the first; on the second, its repo (named as its
 * terminal) on the left, if it has one, and its status on the right; on the third, only
 * for macros, its branch and issue with their GitHub assignees (`TodoItemGithub`).
 * Items with children can be collapsed and expanded. Name and status come from the
 * database and are shown as they are (not translated).
 * Clicking the row (or Enter/Space on it) selects the item. Double-clicking it (or F2)
 * opens its popup. A macro can be dragged onto an epic, and a task onto a macro, to move
 * it there. Tasks do not receive dragged items.
 */
export function TodoItem({
  item,
  selectedKey,
  onSelect,
  onEdit,
}: {
  item: TodoNode;
  selectedKey: string | null;
  onSelect: (item: TodoNode) => void;
  onEdit: (item: TodoNode) => void;
}) {
  const [expanded, setExpanded] = useState(true);
  const hasChildren = item.children.length > 0;
  const selected = item.key === selectedKey;
  const drag = useTodoDrag();
  const draggable = isDraggable(item.type);
  const receives = item.type !== "task";
  const dropTarget = drag.overKey === item.key;

  const rowClass = [
    "todo-item__row",
    selected && "todo-item__row--selected",
    drag.dragged?.key === item.key && "todo-item__row--dragging",
    dropTarget && "todo-item__row--drop-target",
  ]
    .filter(Boolean)
    .join(" ");

  function dragStart(event: DragEvent<HTMLDivElement>) {
    event.dataTransfer.effectAllowed = "move";
    event.dataTransfer.setData("text/plain", item.key);
    drag.start(item);
  }

  function dragOver(event: DragEvent<HTMLDivElement>) {
    if (!drag.canDrop(item)) return;
    event.preventDefault();
    event.dataTransfer.dropEffect = "move";
    if (!dropTarget) drag.over(item.key);
  }

  function dragLeave(event: DragEvent<HTMLDivElement>) {
    // Ignore moves between the elements inside the row.
    if (event.currentTarget.contains(event.relatedTarget as Node | null)) return;
    if (dropTarget) drag.over(null);
  }

  function drop(event: DragEvent<HTMLDivElement>) {
    event.preventDefault();
    drag.drop(item);
  }

  function key(event: KeyboardEvent<HTMLDivElement>) {
    if (event.target !== event.currentTarget) return;
    if (event.key === "F2") {
      event.preventDefault();
      onEdit(item);
      return;
    }
    if (event.key !== "Enter" && event.key !== " ") return;
    event.preventDefault();
    onSelect(item);
  }

  return (
    <li className={`todo-item todo-item--${item.type}`}>
      <div
        className={rowClass}
        tabIndex={0}
        aria-current={selected || undefined}
        draggable={draggable}
        onClick={() => onSelect(item)}
        onDoubleClick={() => onEdit(item)}
        onKeyDown={key}
        onDragStart={draggable ? dragStart : undefined}
        onDragEnd={draggable ? drag.end : undefined}
        onDragOver={receives ? dragOver : undefined}
        onDragLeave={receives ? dragLeave : undefined}
        onDrop={receives ? drop : undefined}
      >
        <div className="todo-item__line">
          {hasChildren ? (
            <TodoItemToggle expanded={expanded} onToggle={() => setExpanded((value) => !value)} />
          ) : (
            <span className="todo-item__toggle-spacer" />
          )}
          <TodoItemType type={item.type} />
          <span className="todo-item__name" title={item.name}>
            {item.name}
          </span>
        </div>
        <div className="todo-item__line todo-item__line--end">
          {item.repo_name && <TodoItemRepo name={item.repo_name} />}
          <TodoItemStatus name={item.status_name} />
        </div>
        {item.github && <TodoItemGithub github={item.github} />}
      </div>
      {hasChildren && expanded && <TodoList items={item.children} selectedKey={selectedKey} onSelect={onSelect} onEdit={onEdit} />}
    </li>
  );
}
