import type { KeyboardEvent, MouseEvent } from "react";
import IconAdd from "~icons/codicon/add";
import { useOpenRepoTerminal } from "~/components/terminals/useOpenRepoTerminal";
import { useRepoTerminalStatus } from "~/components/terminals/useRepoTerminalStatus";
import { useTranslation } from "~/i18n";
import type { Repo } from "~/lib/api/repos";
import { repoDisplayName } from "~/lib/repoName";

/**
 * "+" (codicon `add`) at the right of a repo in the sidebar: opens a terminal in its local
 * folder, as the project context menu does. Disabled if the repo has no folder or already
 * has a terminal; the tooltip says why.
 */
export function RepoTerminalButton({ projectId, repo }: { projectId: number; repo: Repo }) {
  const t = useTranslation("repoTerminalButton");
  const status = useRepoTerminalStatus(repo);
  const openTerminal = useOpenRepoTerminal(projectId, repo);

  let hint = t("open").replace("{repo}", repoDisplayName(repo));
  if (status === "open") hint = t("alreadyOpen");
  else if (status === "noPath") hint = t("noPath");

  // The button is inside the repo entry: it must not select the repo.
  function press(event: MouseEvent) {
    event.stopPropagation();
    openTerminal();
  }

  return (
    <button
      type="button"
      className="repo-terminal-button"
      title={hint}
      aria-label={hint}
      disabled={status !== "ready"}
      onClick={press}
      onKeyDown={(event: KeyboardEvent) => event.stopPropagation()}
    >
      <IconAdd />
    </button>
  );
}
