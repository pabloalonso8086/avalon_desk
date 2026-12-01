import { useEffect, useState } from "react";
import { ResizeHandle } from "~/components/layout/ResizeHandle";
import { useTerminals } from "~/components/terminals/TerminalsProvider";
import { useTranslation } from "~/i18n";
import type { TodoNode } from "~/lib/api/items";
import { MinionTabs } from "./MinionTabs";
import type { MinionTabId } from "./MinionTabs";
import { NotesEditor } from "./NotesEditor";
import { SpecsView } from "./SpecsView";
import { TerminalView } from "./TerminalView";

/** Height of the terminal panel (px). Not persisted. */
const TERMINAL_HEIGHT = { default: 280, min: 100, max: 900 };

/**
 * Center column of the project view:
 * - Top: tabs ("Notes", with the macro's notes file; "Specs", its Faro specs read from
 *   GitHub). For now only for macros. The chosen tab is kept when the macro changes.
 * - Bottom: the terminal shown for this project, below a draggable separator.
 * Terminals are opened and listed from the sidebar (one per repository). This view holds
 * the ones of its project: they stay alive (hidden) while another one is shown, until
 * their shell ends. Selecting a macro whose repository has a terminal shows it (only macros
 * open terminals; epics have no repository).
 */
export function Minion({ projectId, item }: { projectId: number; item: TodoNode | null }) {
  const t = useTranslation("minion");
  const { terminals, shown, show, remove, setAgent, userInput } = useTerminals();
  const [terminalHeight, setTerminalHeight] = useState(TERMINAL_HEIGHT.default);
  const [tab, setTab] = useState<MinionTabId>("notes");

  const own = terminals.filter((session) => session.projectId === projectId);
  const shownRepo = shown[projectId] ?? null;
  const panelOpen = shownRepo !== null && own.some((session) => session.repoId === shownRepo);
  const macro = item?.type === "macro" ? item : null;

  const itemRepo = macro ? macro.repo_id : null;
  const itemHasTerminal = itemRepo !== null && own.some((session) => session.repoId === itemRepo);
  useEffect(() => {
    if (itemRepo !== null && itemHasTerminal) show(projectId, itemRepo);
  }, [itemRepo, itemHasTerminal, projectId, show]);

  return (
    <div className="minion">
      <div className="minion__top">
        {macro && (
          <>
            <MinionTabs active={tab} onChange={setTab} />
            {tab === "notes" ? (
              <NotesEditor key={macro.key} item={{ kind: "macro", id: macro.id }} />
            ) : (
              <SpecsView key={macro.key} macroId={macro.id} />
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
        {own.map((session) => (
          <TerminalView
            key={session.repoId}
            cwd={session.cwd}
            visible={session.repoId === shownRepo}
            onExit={() => remove(session.repoId)}
            onError={() => remove(session.repoId, true)}
            onAgent={(state) => setAgent(session.repoId, state)}
            onInput={() => userInput(session.repoId)}
          />
        ))}
      </div>
    </div>
  );
}
