import { useNavigate } from "@tanstack/react-router";
import { ContextMenuItem } from "~/components/context-menu/ContextMenuItem";
import { RepoTerminalIcon } from "~/components/terminals/RepoTerminalIcon";
import type { RepoTerminalStatus } from "~/components/terminals/RepoTerminalIcon";
import { useTerminals } from "~/components/terminals/TerminalsProvider";
import { useTranslation } from "~/i18n";
import type { TodoNode } from "~/lib/api/items";
import { folderName } from "~/lib/repoName";

/**
 * Option of the context menu of a macro that opens a terminal in the local folder of its
 * repo, owned by that macro, and opens its project to show it. Disabled if the macro has
 * no repo, the repo has no folder, or the repo already has a terminal (one per repository,
 * spec/data-model.md, "Bloqueo de repositorio").
 */
export function TodoItemTerminalItem({ item, onClose }: { item: TodoNode; onClose: () => void }) {
  const t = useTranslation("todoItemTerminalItem");
  const navigate = useNavigate();
  const { terminals, open } = useTerminals();
  const repoId = item.repo_id;
  const cwd = item.repo_path;

  let status: RepoTerminalStatus = "ready";
  if (repoId === null) status = "noRepo";
  else if (!cwd) status = "noPath";
  else if (terminals.some((session) => session.repoId === repoId)) status = "open";

  function openTerminal() {
    if (status !== "ready" || repoId === null || !cwd) return;
    const projectId = item.project_id;
    const name = item.repo_name ?? folderName(cwd);
    open({ repoId, macroId: item.id, macroName: item.name, cwd, name, projectId });
    void navigate({ to: "/projects/$projectId", params: { projectId: String(projectId) } });
  }

  return (
    <ContextMenuItem
      label={t("open")}
      icon={<RepoTerminalIcon status={status} />}
      disabled={status !== "ready"}
      onSelect={openTerminal}
      onClose={onClose}
    />
  );
}
