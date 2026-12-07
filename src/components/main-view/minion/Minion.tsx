import { useEffect, useRef, useState } from "react";
import { ResizeHandle } from "~/components/layout/ResizeHandle";
import { useTerminals } from "~/components/terminals/TerminalsProvider";
import { useTranslation } from "~/i18n";
import type { TodoNode } from "~/lib/api/items";
import { MinionTabs } from "./MinionTabs";
import type { MinionTabId } from "./MinionTabs";
import { NotesEditor } from "./NotesEditor";
import { SpecsView } from "./SpecsView";
import { TerminalHeader } from "./TerminalHeader";
import { TerminalView } from "./TerminalView";

/** Height of the terminal panel (px). Not persisted. */
const TERMINAL_HEIGHT = { default: 280, min: 100, max: 900 };

const MACRO_TABS: readonly MinionTabId[] = ["notes", "specs"];
const ITEM_TABS: readonly MinionTabId[] = ["notes"];

/**
 * Center column of the project view:
 * - Top: tabs of the selected epic, macro or task: "Notes", with its notes file, and only
 *   for macros "Specs", its Faro specs read from GitHub. The chosen tab is kept when the
 *   macro changes. Nothing when the project itself is selected.
 * - Bottom: the terminal shown for this project, below a draggable separator, with a top
 *   bar (`TerminalHeader`: repository and branch, maximize and close).
 * Maximizing the terminal (`maximized`, kept by `MainView`, which hides the ToDo column)
 * gives it the most height the separator would give it by hand: all the height of the
 * column, up to `TERMINAL_HEIGHT.max`. Restoring it brings back the height it had. It is
 * restored by itself when the panel closes.
 * Terminals are opened and listed from the sidebar (one per repository). This view holds
 * the ones of its project: they stay alive (hidden) while another one is shown, until
 * their shell ends. Selecting a macro whose repository has a terminal shows it (only macros
 * open terminals; epics have no repository).
 */
export function Minion({
  projectId,
  item,
  maximized,
  onMaximizedChange,
}: {
  projectId: number;
  item: TodoNode | null;
  maximized: boolean;
  onMaximizedChange: (maximized: boolean) => void;
}) {
  const t = useTranslation("minion");
  const { terminals, shown, show, remove, setAgent, userInput, opened } = useTerminals();
  const [terminalHeight, setTerminalHeight] = useState(TERMINAL_HEIGHT.default);
  const [tab, setTab] = useState<MinionTabId>("notes");
  const topRef = useRef<HTMLDivElement>(null);
  // Height before maximizing, brought back when restoring.
  const heightBeforeMaximize = useRef(TERMINAL_HEIGHT.default);

  const own = terminals.filter((session) => session.projectId === projectId);
  const shownRepo = shown[projectId] ?? null;
  const shownSession = own.find((session) => session.repoId === shownRepo) ?? null;
  const panelOpen = shownSession !== null;
  const macro = item?.type === "macro" ? item : null;
  // Epics and tasks only have notes; the chosen tab comes back with the next macro.
  const shownTab: MinionTabId = macro ? tab : "notes";

  const itemRepo = macro ? macro.repo_id : null;
  const itemHasTerminal = itemRepo !== null && own.some((session) => session.repoId === itemRepo);
  useEffect(() => {
    if (itemRepo !== null && itemHasTerminal) show(projectId, itemRepo);
  }, [itemRepo, itemHasTerminal, projectId, show]);

  function toggleMaximize() {
    if (maximized) {
      setTerminalHeight(heightBeforeMaximize.current);
      onMaximizedChange(false);
      return;
    }
    heightBeforeMaximize.current = terminalHeight;
    onMaximizedChange(true);
  }

  // Maximized: once the ToDo column is hidden, the top part gives up all its height (the
  // separator stops there too).
  useEffect(() => {
    if (!maximized) return;
    const top = topRef.current?.offsetHeight ?? 0;
    setTerminalHeight((height) => Math.min(TERMINAL_HEIGHT.max, height + top));
  }, [maximized]);

  // Without a terminal on screen there is nothing maximized.
  useEffect(() => {
    if (panelOpen || !maximized) return;
    setTerminalHeight(heightBeforeMaximize.current);
    onMaximizedChange(false);
  }, [panelOpen, maximized, onMaximizedChange]);

  return (
    <div className="minion">
      <div className="minion__top" ref={topRef}>
        {item && (
          <>
            <MinionTabs tabs={macro ? MACRO_TABS : ITEM_TABS} active={shownTab} onChange={setTab} />
            {macro && shownTab === "specs" ? (
              <SpecsView key={macro.key} projectId={projectId} macroId={macro.id} repoId={macro.repo_id} />
            ) : (
              <NotesEditor key={item.key} item={{ kind: item.type, id: item.id }} />
            )}
          </>
        )}
      </div>
      {panelOpen && (
        <ResizeHandle
          label={t("resizeTerminal")}
          direction="vertical"
          resizes="after"
          size={terminalHeight}
          min={TERMINAL_HEIGHT.min}
          max={TERMINAL_HEIGHT.max}
          defaultSize={TERMINAL_HEIGHT.default}
          onResize={setTerminalHeight}
          onResizeEnd={setTerminalHeight}
        />
      )}
      <div className="minion__terminals" style={{ height: terminalHeight }} hidden={!panelOpen}>
        {shownSession && (
          <TerminalHeader
            session={shownSession}
            maximized={maximized}
            onToggleMaximize={toggleMaximize}
            onClose={() => remove(shownSession.repoId)}
          />
        )}
        <div className="minion__terminal-views">
          {own.map((session) => (
            <TerminalView
              key={session.repoId}
              projectId={session.projectId}
              repoId={session.repoId}
              cwd={session.cwd}
              visible={session.repoId === shownRepo}
              onExit={() => remove(session.repoId)}
              onError={() => remove(session.repoId, true)}
              onAgent={(state) => setAgent(session.repoId, state)}
              onInput={() => userInput(session.repoId)}
              onOpen={(sessionId) => opened(session.repoId, sessionId, session.macroId)}
            />
          ))}
        </div>
      </div>
    </div>
  );
}
