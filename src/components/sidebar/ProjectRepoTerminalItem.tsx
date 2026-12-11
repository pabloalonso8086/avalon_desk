import { ContextMenuItem } from "~/components/context-menu/ContextMenuItem";
import { RepoTerminalIcon } from "~/components/terminals/RepoTerminalIcon";
import { useOpenRepoTerminal } from "~/components/terminals/useOpenRepoTerminal";
import { useRepoTerminalStatus } from "~/components/terminals/useRepoTerminalStatus";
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
  const status = useRepoTerminalStatus(repo);
  const openTerminal = useOpenRepoTerminal(projectId, repo);
  const name = repoDisplayName(repo);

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
