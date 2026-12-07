import { useCallback, useEffect, useMemo, useState } from "react";
import { ItemDialog } from "~/components/item-editor/ItemDialog";
import type { ItemEditorTarget } from "~/components/item-editor/itemEditorTarget";
import { ResizeHandle } from "~/components/layout/ResizeHandle";
import { useTranslation } from "~/i18n";
import { findTodoPath, moveMacroToEpic, moveTaskToMacro, onMacrosMerged } from "~/lib/api/items";
import type { ItemDetail, ItemType, TodoNode } from "~/lib/api/items";
import { parentRef } from "~/lib/itemRules";
import { useProjectSelectionRequest, usePublishLocation } from "./CurrentLocationProvider";
import { FileExplorer } from "./explorer/FileExplorer";
import { useMainViewPanels } from "./MainViewPanelsProvider";
import { Minion } from "./minion/Minion";
import { ToDo } from "./todo/ToDo";
import { useProjectTree } from "./useProjectTree";

/** Width of the ToDo column (px). Not persisted. */
const TODO_WIDTH = { default: 480, min: 240, max: 960 };

/** Width of the file explorer column (px). Not persisted. */
const EXPLORER_WIDTH = { default: 280, min: 180, max: 600 };

/**
 * View of one project, in three columns with draggable separators:
 * ToDo (left), minion (center) and file explorer (right). The side columns are shown
 * or hidden from the title bar; hiding them keeps their state (they are not unmounted).
 * Maximizing the terminal of the minion also hides the ToDo column, until it is restored.
 * The whole view is hidden (not unmounted) while another project or view is active.
 * The selected ToDo item is the current location: the file explorer shows its repo, the
 * title bar shows its path and new items are added to it. While active, the view
 * publishes that location for the title bar.
 */
export function MainView({ projectId, active }: { projectId: number; active: boolean }) {
  const t = useTranslation("mainView");
  const { todoVisible, explorerVisible } = useMainViewPanels();
  const [todoWidth, setTodoWidth] = useState(TODO_WIDTH.default);
  const [explorerWidth, setExplorerWidth] = useState(EXPLORER_WIDTH.default);
  // Terminal maximized from its bar: the ToDo column is hidden meanwhile (not saved).
  const [terminalMaximized, setTerminalMaximized] = useState(false);
  const showTodo = todoVisible && !terminalMaximized;
  const { state, reload } = useProjectTree(projectId, active);
  const [selectedKey, setSelectedKey] = useState<string | null>(null);
  const [editor, setEditor] = useState<ItemEditorTarget | null>(null);
  const [todoError, setTodoError] = useState<string | null>(null);
  const publishLocation = usePublishLocation();
  const selectionRequest = useProjectSelectionRequest();

  // The sidebar asked to select this project itself, as the project part of the title bar does.
  useEffect(() => {
    if (selectionRequest?.projectId === projectId) setSelectedKey(null);
  }, [selectionRequest, projectId]);

  // Selected item and its upper items. Refreshed with the new data after every reload.
  const path = useMemo(
    () => (state.kind === "ready" && selectedKey ? findTodoPath(state.items, selectedKey) : []),
    [state, selectedKey],
  );
  const selected = path.length > 0 ? path[path.length - 1] : null;

  useEffect(() => {
    if (!active || state.kind !== "ready") return;
    publishLocation({
      projectId,
      projectName: state.projectName,
      segments: path.map((node) => ({ key: node.key, type: node.type, name: node.name })),
      item: selected
        ? {
            type: selected.type,
            id: selected.id,
            name: selected.name,
            repoId: selected.repo_id,
            repoPath: selected.repo_path,
          }
        : null,
      select: setSelectedKey,
    });
  }, [active, state, path, selected, projectId, publishLocation]);

  function add(type: ItemType) {
    setEditor({ mode: "create", type, parent: parentRef(selected, projectId), parentNode: selected });
  }

  function edit(item: TodoNode) {
    setSelectedKey(item.key);
    setEditor({ mode: "edit", type: item.type, id: item.id });
  }

  // The saved item may be another one: a macro given the branch of another macro was
  // merged into it.
  function saved(item: ItemDetail) {
    setEditor(null);
    setSelectedKey(`${item.kind}_${item.id}`);
    reload();
  }

  // A selected macro merged into another one (from its terminal) leaves its place to it.
  useEffect(() => {
    const unlisten = onMacrosMerged(({ from, into }) =>
      setSelectedKey((key) => (key === `macro_${from}` ? `macro_${into}` : key)),
    );
    return () => void unlisten.then((stop) => stop());
  }, []);

  const moveItem = useCallback(
    (item: TodoNode, target: TodoNode) => {
      setTodoError(null);
      const move = item.type === "task" ? moveTaskToMacro(item.id, target.id) : moveMacroToEpic(item.id, target.id);
      move
        .then(() => {
          setSelectedKey(item.key);
          reload();
        })
        .catch((reason: unknown) => {
          const code = String(reason);
          if (code === "item_move_other_project") setTodoError(t("moveOtherProject"));
          else if (code === "item_move_other_repo") setTodoError(t("moveOtherRepo"));
          else setTodoError(`${t("moveError")} ${code}`);
        });
    },
    [reload, t],
  );

  return (
    <div className="main-view" hidden={!active}>
      <section className="main-view__todo" style={{ width: todoWidth }} hidden={!showTodo}>
        <ToDo
          state={state}
          selected={selected}
          onSelect={(item) => setSelectedKey(item.key)}
          onEdit={edit}
          onAdd={add}
          onMove={moveItem}
          error={todoError}
        />
      </section>
      {showTodo && (
        <ResizeHandle
          label={t("resizeColumns")}
          size={todoWidth}
          min={TODO_WIDTH.min}
          max={TODO_WIDTH.max}
          defaultSize={TODO_WIDTH.default}
          onResize={setTodoWidth}
          onResizeEnd={setTodoWidth}
        />
      )}
      <section className="main-view__minion">
        <Minion
          projectId={projectId}
          item={selected}
          maximized={terminalMaximized}
          onMaximizedChange={setTerminalMaximized}
        />
      </section>
      {explorerVisible && (
        <ResizeHandle
          label={t("resizeExplorer")}
          resizes="after"
          size={explorerWidth}
          min={EXPLORER_WIDTH.min}
          max={EXPLORER_WIDTH.max}
          defaultSize={EXPLORER_WIDTH.default}
          onResize={setExplorerWidth}
          onResizeEnd={setExplorerWidth}
        />
      )}
      <section className="main-view__explorer" style={{ width: explorerWidth }} hidden={!explorerVisible}>
        <FileExplorer item={selected} />
      </section>
      {editor && (
        <ItemDialog
          projectId={projectId}
          target={editor}
          onClose={() => setEditor(null)}
          onSaved={saved}
          onChanged={reload}
        />
      )}
    </div>
  );
}
