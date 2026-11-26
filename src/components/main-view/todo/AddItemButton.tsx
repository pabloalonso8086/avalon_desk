import { ItemTypeIcon } from "~/components/items/ItemTypeIcon";
import { useTranslation } from "~/i18n";
import type { ItemType } from "~/lib/api/items";

/** Icon-only button that adds an epic, macro or task. The text goes in the tooltip. */
export function AddItemButton({
  type,
  disabled,
  onClick,
}: {
  type: ItemType;
  disabled: boolean;
  onClick: () => void;
}) {
  const t = useTranslation("addItemButton");
  const label = t(type);
  return (
    <button type="button" className="todo-toolbar__button" aria-label={label} title={label} disabled={disabled} onClick={onClick}>
      <ItemTypeIcon type={type} />
    </button>
  );
}
