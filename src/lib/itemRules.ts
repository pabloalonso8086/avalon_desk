import type { ItemKind, ItemRef, ItemType, TodoNode } from "~/lib/api/items";

/** Types that can hang from each level: epics > macros > tasks. Macros can also hang from the project. */
const ALLOWED_CHILDREN: Record<ItemKind, ItemType[]> = {
  project: ["epic", "macro"],
  epic: ["macro"],
  macro: ["task"],
  task: [],
};

/** Whether an item of `type` can be added to the current item (null: the project itself). */
export function canAdd(type: ItemType, current: TodoNode | null): boolean {
  return ALLOWED_CHILDREN[current?.type ?? "project"].includes(type);
}

/** Parent of the items added from the current item (null: the project itself). */
export function parentRef(current: TodoNode | null, projectId: number): ItemRef {
  return current ? { kind: current.type, id: current.id } : { kind: "project", id: projectId };
}
