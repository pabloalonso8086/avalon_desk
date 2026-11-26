import { useTranslation } from "~/i18n";
import type { ItemType, TodoNode } from "~/lib/api/items";
import { canAdd } from "~/lib/itemRules";
import { AddItemButton } from "./AddItemButton";

const ADDABLE_TYPES: ItemType[] = ["epic", "macro", "task"];

/**
 * Top bar of the ToDo: title on the left, add buttons on the right. New items are added
 * to the current item (the selected one, or the project without selection); the buttons
 * of the types it cannot hold are disabled.
 */
export function TodoToolbar({ current, onAdd }: { current: TodoNode | null; onAdd: (type: ItemType) => void }) {
  const t = useTranslation("todoToolbar");
  return (
    <div className="todo-toolbar">
      <h2 className="todo-toolbar__title">{t("title")}</h2>
      <div className="todo-toolbar__actions" role="toolbar" aria-label={t("actions")}>
        {ADDABLE_TYPES.map((type) => (
          <AddItemButton key={type} type={type} disabled={!canAdd(type, current)} onClick={() => onAdd(type)} />
        ))}
      </div>
    </div>
  );
}
