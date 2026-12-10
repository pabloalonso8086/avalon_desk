import { useNavigate } from "@tanstack/react-router";
import { ContextMenu } from "~/components/context-menu/ContextMenu";
import type { ContextMenuPoint } from "~/components/context-menu/ContextMenu";
import { ContextMenuItem } from "~/components/context-menu/ContextMenuItem";
import { useTerminals } from "~/components/terminals/TerminalsProvider";
import { useTranslation } from "~/i18n";
import type { TodoNode } from "~/lib/api/items";
import { notePath } from "~/lib/api/notes";
import { faroCommands, isSafeSlug } from "~/lib/faro";
import { LighthouseIcon } from "./LighthouseIcon";
import { TodoItemTerminalItem } from "./TodoItemTerminalItem";

/**
 * Context menu of a ToDo item. On macros, first *Open terminal* (`TodoItemTerminalItem`).
 * Then *Create change from specs*: types
 * `/faro:cambio <slug>` in the terminal of the macro's repo, with the macro's notes file
 * as specs, and shows that terminal. Enabled only for macros whose repo has an open
 * terminal (opened by any macro) with Claude Code waiting for orders (`idle` or `done`).
 * Terminals live in their project view, so it opens that project (from the Personal view,
 * for instance) to show it.
 */
export function TodoItemContextMenu({
  item,
  at,
  onClose,
}: {
  item: TodoNode;
  at: ContextMenuPoint;
  onClose: () => void;
}) {
  const t = useTranslation("todoItemContextMenu");
  const { terminals, agents, show, send } = useTerminals();
  const navigate = useNavigate();
  const repoId = item.type === "macro" ? item.repo_id : null;
  const session = repoId === null ? undefined : terminals.find((open) => open.repoId === repoId);
  const agent = repoId === null ? undefined : agents[repoId];
  const ready = session !== undefined && (agent === "idle" || agent === "done") && isSafeSlug(item.slug);

  async function createChange() {
    if (!session) return;
    const path = await notePath({ kind: "macro", id: item.id });
    show(session.projectId, session.repoId);
    void navigate({ to: "/projects/$projectId", params: { projectId: String(session.projectId) } });
    await send(session.repoId, faroCommands.change(item.slug, path), { macroId: item.id });
  }

  return (
    <ContextMenu at={at} label={t("label")} onClose={onClose}>
      {item.type === "macro" && <TodoItemTerminalItem item={item} onClose={onClose} />}
      <ContextMenuItem
        label={t("createChange")}
        icon={<LighthouseIcon />}
        disabled={!ready}
        onSelect={() => {
          createChange().catch((error: unknown) => console.error("Could not send the Faro command", error));
        }}
        onClose={onClose}
      />
    </ContextMenu>
  );
}
