import type { ItemDetail, ItemRef, ItemType, TodoNode } from "~/lib/api/items";

/** What the item popup is doing: creating an item under a parent, or editing one. */
export type ItemEditorTarget =
  | {
      mode: "create";
      type: ItemType;
      parent: ItemRef;
      /** Parent shown in the ToDo (null: the project itself). Its repo is suggested for the new item. */
      parentNode: TodoNode | null;
      /** New epic only: macro without epic that goes inside it once created. */
      forMacro?: ItemDetail;
    }
  | { mode: "edit"; type: ItemType; id: number };
