import type { TodoNode } from "~/lib/api/items";
import { TodoItem } from "./TodoItem";

/**
 * One level of the ToDo list. The list adds no indent: each item is indented by its
 * type (see `.todo-item--*` in the global styles).
 */
export function TodoList({
  items,
  selectedKey,
  onSelect,
  onEdit,
}: {
  items: TodoNode[];
  selectedKey: string | null;
  onSelect: (item: TodoNode) => void;
  onEdit: (item: TodoNode) => void;
}) {
  return (
    <ul className="todo-list">
      {items.map((item) => (
        <TodoItem key={item.key} item={item} selectedKey={selectedKey} onSelect={onSelect} onEdit={onEdit} />
      ))}
    </ul>
  );
}
