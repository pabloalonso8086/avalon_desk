import { useCallback, useState } from "react";
import type { KeyboardEvent, MouseEvent } from "react";
import type { ContextMenuPoint } from "~/components/context-menu/ContextMenu";
import { TodoItemContextMenu } from "~/components/main-view/todo/TodoItemContextMenu";
import { TodoItemType } from "~/components/main-view/todo/TodoItemType";
import type { TodoNode } from "~/lib/api/items";
import { menuPoint } from "../menuPoint";

/**
 * Card of an item in a day of the calendar: its type and its name (user data, not
 * translated). Clicking it (or Enter/Space) selects the item; double-clicking it (or F2)
 * opens its popup; the right button (or the context menu key) selects it and opens the
 * same context menu as in the project ToDo.
 */
export function CalendarItemCard({
  item,
  projectName,
  selected,
  onSelect,
  onEdit,
}: {
  item: TodoNode;
  /** Project of the item, shown in the tooltip. */
  projectName: string;
  selected: boolean;
  onSelect: (item: TodoNode) => void;
  onEdit: (item: TodoNode) => void;
}) {
  const [menuAt, setMenuAt] = useState<ContextMenuPoint | null>(null);
  const closeMenu = useCallback(() => setMenuAt(null), []);

  function key(event: KeyboardEvent<HTMLDivElement>) {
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
    <li className="calendar-card__wrapper">
      <div
        className={`calendar-card calendar-card--${item.type}${selected ? " calendar-card--selected" : ""}`}
        tabIndex={0}
        title={`${projectName} · ${item.name}`}
        aria-current={selected || undefined}
        onClick={() => onSelect(item)}
        onDoubleClick={() => onEdit(item)}
        onKeyDown={key}
        onContextMenu={openMenu}
      >
        <TodoItemType type={item.type} status={item.status_name} />
        <span className="calendar-card__name">{item.name}</span>
      </div>
      {menuAt && <TodoItemContextMenu item={item} at={menuAt} onClose={closeMenu} />}
    </li>
  );
}
