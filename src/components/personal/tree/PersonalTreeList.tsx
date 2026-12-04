import type { TodoNode } from "~/lib/api/items";
import { PersonalTreeItem } from "./PersonalTreeItem";

/** One level of the Personal tree. Each level is indented below its parent. */
export function PersonalTreeList({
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
    <ul className="personal-tree__list">
      {items.map((item) => (
        <PersonalTreeItem key={item.key} item={item} selectedKey={selectedKey} onSelect={onSelect} onEdit={onEdit} />
      ))}
    </ul>
  );
}
