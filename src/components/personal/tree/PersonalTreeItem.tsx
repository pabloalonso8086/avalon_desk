import { useCallback, useState } from "react";
import type { KeyboardEvent, MouseEvent } from "react";
import type { ContextMenuPoint } from "~/components/context-menu/ContextMenu";
import { TodoItemContextMenu } from "~/components/main-view/todo/TodoItemContextMenu";
import { TodoItemToggle } from "~/components/main-view/todo/TodoItemToggle";
import { TodoItemType } from "~/components/main-view/todo/TodoItemType";
import type { TodoNode } from "~/lib/api/items";
import { menuPoint } from "../menuPoint";
import { PersonalDeadline } from "./PersonalDeadline";
import { PersonalTreeList } from "./PersonalTreeList";

/**
 * One epic, macro or task of the Personal tree, in a single line: toggle, type, name and,
 * on the right, its deadline. Its lower items hang below it and can be collapsed.
 * Clicking it (or Enter/Space) selects it; double-clicking it (or F2) opens its popup. The
 * right button (or the context menu key) selects it and opens the same context menu as
 * in the project ToDo (`TodoItemContextMenu`).
 */
export function PersonalTreeItem({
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
  const [menuAt, setMenuAt] = useState<ContextMenuPoint | null>(null);
  const closeMenu = useCallback(() => setMenuAt(null), []);
  const hasChildren = item.children.length > 0;
  const selected = item.key === selectedKey;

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

  function openMenu(event: MouseEvent<HTMLDivElement>) {
    event.preventDefault();
    onSelect(item);
    setMenuAt(menuPoint(event));
  }

  return (
    <li className="personal-tree__item">
      <div
        className={`personal-tree__row${selected ? " personal-tree__row--selected" : ""}`}
        tabIndex={0}
        aria-current={selected || undefined}
        onClick={() => onSelect(item)}
        onDoubleClick={() => onEdit(item)}
        onKeyDown={key}
        onContextMenu={openMenu}
      >
        {hasChildren ? (
          <TodoItemToggle expanded={expanded} onToggle={() => setExpanded((value) => !value)} />
        ) : (
          <span className="todo-item__toggle-spacer" />
        )}
        <TodoItemType type={item.type} status={item.status_name} />
        <span className="personal-tree__name" title={item.name}>
          {item.name}
        </span>
        <PersonalDeadline deadline={item.deadline} />
      </div>
      {menuAt && <TodoItemContextMenu item={item} at={menuAt} onClose={closeMenu} />}
      {hasChildren && expanded && (
        <PersonalTreeList items={item.children} selectedKey={selectedKey} onSelect={onSelect} onEdit={onEdit} />
      )}
    </li>
  );
}
