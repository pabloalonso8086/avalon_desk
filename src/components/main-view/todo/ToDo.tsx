import { useTranslation } from "~/i18n";
import type { ItemType, TodoNode } from "~/lib/api/items";
import type { ProjectTreeState } from "../useProjectTree";
import { TodoDragProvider } from "./TodoDragProvider";
import { TodoList } from "./TodoList";
import { TodoToolbar } from "./TodoToolbar";

/**
 * Epics, macros and tasks of one project, nested by hierarchy, with a top bar to add items.
 * Clicking an item selects it; double-clicking it (or F2) opens its popup.
 * Dragging a macro onto an epic, or a task onto a macro, moves it there (`onMove`); a
 * failed move shows `error`. With `filtered`, `state` holds only the items of the repo
 * chosen in the sidebar.
 */
export function ToDo({
  state,
  selected,
  onSelect,
  onEdit,
  onAdd,
  onMove,
  filtered,
  error,
}: {
  state: ProjectTreeState;
  selected: TodoNode | null;
  onSelect: (item: TodoNode) => void;
  onEdit: (item: TodoNode) => void;
  onAdd: (type: ItemType) => void;
  onMove: (item: TodoNode, target: TodoNode) => void;
  /** Only the items of one repo are shown. */
  filtered: boolean;
  /** Error of the last action on the list (moving an item). */
  error: string | null;
}) {
  const t = useTranslation("todo");
  return (
    <div className="todo">
      <TodoToolbar current={selected} onAdd={onAdd} />
      {error && <p className="todo__message todo__message--error">{error}</p>}
      {state.kind === "loading" && <p className="todo__message">{t("loading")}</p>}
      {state.kind === "error" && (
        <p className="todo__message todo__message--error">
          {t("loadError")} {state.message}
        </p>
      )}
      {state.kind === "ready" &&
        (state.items.length === 0 ? (
          <p className="todo__message">{filtered ? t("emptyRepo") : t("empty")}</p>
        ) : (
          <TodoDragProvider onMove={onMove}>
            <TodoList items={state.items} selectedKey={selected?.key ?? null} onSelect={onSelect} onEdit={onEdit} />
          </TodoDragProvider>
        ))}
    </div>
  );
}
