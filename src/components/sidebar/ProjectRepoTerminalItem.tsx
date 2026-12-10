import { useNavigate } from "@tanstack/react-router";
import { ContextMenuItem } from "~/components/context-menu/ContextMenuItem";
import { RepoTerminalIcon } from "~/components/terminals/RepoTerminalIcon";
import type { RepoTerminalStatus } from "~/components/terminals/RepoTerminalIcon";
import { useTerminals } from "~/components/terminals/TerminalsProvider";
import { useTranslation } from "~/i18n";
import type { Repo } from "~/lib/api/repos";
import { repoDisplayName } from "~/lib/repoName";

/**
 * Option of the project context menu that opens a terminal in the local folder of one of
 * its repos (name of the repo: user data). The terminal belongs to no macro and shows in
 * the project view. Disabled if the repo has no folder or already has a terminal (one per
 * repository, spec/data-model.md, "Bloqueo de repositorio").
 */
export function ProjectRepoTerminalItem({
  projectId,
  repo,
  onClose,
}: {
  projectId: number;
  repo: Repo;
  onClose: () => void;
}) {
  const t = useTranslation("projectRepoTerminalItem");
  const navigate = useNavigate();
  const { terminals, open } = useTerminals();
  const name = repoDisplayName(repo);

  let status: RepoTerminalStatus = "ready";
  if (!repo.path) status = "noPath";
  else if (terminals.some((session) => session.repoId === repo.id)) status = "open";

  function openTerminal() {
    if (status !== "ready" || !repo.path) return;
    open({ repoId: repo.id, macroId: null, macroName: null, cwd: repo.path, name, projectId });
    void navigate({ to: "/projects/$projectId", params: { projectId: String(projectId) } });
  }

  return (
    <ContextMenuItem
      label={t("open").replace("{repo}", name)}
      icon={<RepoTerminalIcon status={status} />}
      disabled={status !== "ready"}
      onSelect={openTerminal}
      onClose={onClose}
    />
  );
}
