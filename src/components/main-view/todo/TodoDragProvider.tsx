import { createContext, useContext, useMemo, useState } from "react";
import type { ReactNode } from "react";
import type { ItemType, TodoNode } from "~/lib/api/items";

/** Type of item that can receive each draggable type. Epics have nowhere to go; tasks receive nothing. */
const DROP_PARENT: Partial<Record<ItemType, ItemType>> = { macro: "epic", task: "macro" };

type TodoDrag = {
  /** Item being dragged, if any. */
  dragged: TodoNode | null;
  /** Item under the pointer that would receive the dragged one. */
  overKey: string | null;
  start: (item: TodoNode) => void;
  end: () => void;
  over: (key: string | null) => void;
  /** Whether the dragged item can be dropped on this one (a valid parent it is not in yet). */
  canDrop: (target: TodoNode) => boolean;
  drop: (target: TodoNode) => void;
};

const TodoDragContext = createContext<TodoDrag | null>(null);

/** Whether an item of this type can be dragged (it has some type of parent to go to). */
export function isDraggable(type: ItemType): boolean {
  return DROP_PARENT[type] !== undefined;
}

/**
 * Drag and drop of the ToDo list: a macro is dragged onto an epic, or a task onto a
 * macro, to move it there. Tasks never receive items (they are the end of the hierarchy).
 * Uses the HTML5 drag events (the Tauri window has `dragDropEnabled: false`).
 */
export function TodoDragProvider({
  onMove,
  children,
}: {
  onMove: (item: TodoNode, target: TodoNode) => void;
  children: ReactNode;
}) {
  const [dragged, setDragged] = useState<TodoNode | null>(null);
  const [overKey, setOverKey] = useState<string | null>(null);

  const value = useMemo<TodoDrag>(() => {
    const canDrop = (target: TodoNode) =>
      dragged !== null &&
      DROP_PARENT[dragged.type] === target.type &&
      !target.children.some((child) => child.key === dragged.key);
    return {
      dragged,
      overKey,
      start: (item) => setDragged(item),
      end: () => {
        setDragged(null);
        setOverKey(null);
      },
      over: setOverKey,
      canDrop,
      drop: (target) => {
        if (dragged && canDrop(target)) onMove(dragged, target);
        setDragged(null);
        setOverKey(null);
      },
    };
  }, [dragged, overKey, onMove]);

  return <TodoDragContext.Provider value={value}>{children}</TodoDragContext.Provider>;
}

export function useTodoDrag(): TodoDrag {
  const drag = useContext(TodoDragContext);
  if (!drag) throw new Error("useTodoDrag must be used inside TodoDragProvider");
  return drag;
}
