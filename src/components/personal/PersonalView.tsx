import { useEffect, useMemo, useState } from "react";
import { ItemDialog } from "~/components/item-editor/ItemDialog";
import type { ItemEditorTarget } from "~/components/item-editor/itemEditorTarget";
import { ResizeHandle } from "~/components/layout/ResizeHandle";
import { useTranslation } from "~/i18n";
import { onMacrosMerged } from "~/lib/api/items";
import type { ItemDetail, TodoNode } from "~/lib/api/items";
import { PersonalCalendar } from "./calendar/PersonalCalendar";
import { PersonalMinion } from "./PersonalMinion";
import { PersonalTree } from "./tree/PersonalTree";
import { findPersonalItem, usePersonalTree } from "./usePersonalTree";

/** Width of the tree column (px). Not persisted. */
const TREE_WIDTH = { default: 360, min: 240, max: 960 };

/** Width of the calendar column (px). Not persisted. */
const CALENDAR_WIDTH = { default: 560, min: 360, max: 1200 };

/**
 * Personal view (`/personal`), a clone of the project view for the items of every
 * project, in three columns with draggable separators:
 * - Left: the items as a tree, one line each with name and deadline (`PersonalTree`).
 * - Center: the notes of the selected item (`PersonalMinion`).
 * - Right: a month calendar with a card per item on the day of its deadline (`PersonalCalendar`).
 * Selecting an item in the tree or in the calendar selects it in both. Double-clicking it
 * opens its popup, as in the project ToDo.
 */
export function PersonalView() {
  const t = useTranslation("personalView");
  const { state, reload } = usePersonalTree();
  const [treeWidth, setTreeWidth] = useState(TREE_WIDTH.default);
  const [calendarWidth, setCalendarWidth] = useState(CALENDAR_WIDTH.default);
  const [selectedKey, setSelectedKey] = useState<string | null>(null);
  const [editor, setEditor] = useState<{ projectId: number; target: ItemEditorTarget } | null>(null);

  // Refreshed with the new data after every reload.
  const selected = useMemo(
    () => (state.kind === "ready" && selectedKey ? findPersonalItem(state.projects, selectedKey) : null),
    [state, selectedKey],
  );

  function select(item: TodoNode) {
    setSelectedKey(item.key);
  }

  function edit(item: TodoNode) {
    if (state.kind !== "ready") return;
    const found = findPersonalItem(state.projects, item.key);
    if (!found) return;
    setSelectedKey(item.key);
    setEditor({ projectId: found.projectId, target: { mode: "edit", type: item.type, id: item.id } });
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

  return (
    <div className="personal-view">
      <section className="personal-view__tree" style={{ width: treeWidth }}>
        <PersonalTree state={state} selectedKey={selectedKey} onSelect={select} onEdit={edit} />
      </section>
      <ResizeHandle
        label={t("resizeTree")}
        size={treeWidth}
        min={TREE_WIDTH.min}
        max={TREE_WIDTH.max}
        defaultSize={TREE_WIDTH.default}
        onResize={setTreeWidth}
        onResizeEnd={setTreeWidth}
      />
      <section className="personal-view__minion">
        <PersonalMinion item={selected?.node ?? null} />
      </section>
      <ResizeHandle
        label={t("resizeCalendar")}
        resizes="after"
        size={calendarWidth}
        min={CALENDAR_WIDTH.min}
        max={CALENDAR_WIDTH.max}
        defaultSize={CALENDAR_WIDTH.default}
        onResize={setCalendarWidth}
        onResizeEnd={setCalendarWidth}
      />
      <section className="personal-view__calendar" style={{ width: calendarWidth }}>
        <PersonalCalendar
          projects={state.kind === "ready" ? state.projects : []}
          selectedKey={selectedKey}
          onSelect={select}
          onEdit={edit}
        />
      </section>
      {editor && (
        <ItemDialog
          projectId={editor.projectId}
          target={editor.target}
          onClose={() => setEditor(null)}
          onSaved={saved}
          onChanged={reload}
        />
      )}
    </div>
  );
}
