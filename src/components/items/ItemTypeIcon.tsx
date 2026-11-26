import IconBoxes from "~icons/lucide/boxes";
import IconGem from "~icons/lucide/gem";
import IconSquareCheckBig from "~icons/lucide/square-check-big";
import type { ItemType } from "~/lib/api/items";

const ICONS = {
  epic: IconGem,
  macro: IconBoxes,
  task: IconSquareCheckBig,
} as const;

/** Icon of an item type (Lucide): gem = epic, boxes = macro, square-check-big = task. Decorative. */
export function ItemTypeIcon({ type }: { type: ItemType }) {
  const Icon = ICONS[type];
  return <Icon aria-hidden="true" />;
}
