import { ItemTypeIcon } from "~/components/items/ItemTypeIcon";
import { useTranslation } from "~/i18n";
import type { ItemType } from "~/lib/api/items";

/**
 * Type of a ToDo item as its icon, in the color of the type: epic blue, macro orange,
 * task green. The translated type name is its tooltip and accessible name.
 */
export function TodoItemType({ type }: { type: ItemType }) {
  const t = useTranslation("todoItemType");
  return (
    <span className={`todo-item__type todo-item__type--${type}`} title={t(type)} role="img" aria-label={t(type)}>
      <ItemTypeIcon type={type} />
    </span>
  );
}
