import { useMatchRoute, useNavigate } from "@tanstack/react-router";
import IconAdd from "~icons/codicon/add";
import { useCurrentLocation } from "~/components/main-view/CurrentLocationProvider";
import { useTerminals } from "~/components/terminals/TerminalsProvider";
import { useTranslation } from "~/i18n";
import { listRepos } from "~/lib/api/repos";
import { folderName, repoDisplayName } from "~/lib/repoName";

/**
 * "+" next to the "Terminals" title: opens a terminal in the local folder of the repo of
 * the selected epic or macro, in the active project view. One terminal per repository:
 * disabled if that repository already has one, and in the other cases where it cannot
 * open (the tooltip says why).
 */
export function NewTerminalButton() {
  const t = useTranslation("newTerminalButton");
  const location = useCurrentLocation();
  const matchRoute = useMatchRoute();
  const navigate = useNavigate();
  const { terminals, open } = useTerminals();

  const match = matchRoute({ to: "/projects/$projectId" });
  const inProject = Boolean(match && location && String(location.projectId) === match.projectId);
  const item = inProject ? location?.item ?? null : null;
  const cwd = item?.repoPath ?? null;
  const repoId = item?.repoId ?? null;
  const alreadyOpen = repoId !== null && terminals.some((session) => session.repoId === repoId);

  let hint = t("hint");
  if (!item) hint = t("noItem");
  else if (item.type === "task") hint = t("noTask");
  else if (repoId === null) hint = t("noRepo");
  else if (!cwd) hint = t("noPath");
  else if (alreadyOpen) hint = t("alreadyOpen");
  const enabled = Boolean(location && item && item.type !== "task" && repoId !== null && cwd && !alreadyOpen);

  async function openTerminal() {
    if (!location || !item || repoId === null || !cwd || alreadyOpen) return;
    const projectId = location.projectId;
    let name = folderName(cwd);
    try {
      const repo = (await listRepos(projectId)).find((candidate) => candidate.id === repoId);
      if (repo) name = repoDisplayName(repo) || name;
    } catch {
      // Without the URL the folder name is used.
    }
    open({ repoId, cwd, name, projectId });
    void navigate({ to: "/projects/$projectId", params: { projectId: String(projectId) } });
  }

  return (
    <button
      type="button"
      className="terminal-menu__add"
      title={hint}
      aria-label={hint}
      disabled={!enabled}
      onClick={() => void openTerminal()}
    >
      <IconAdd />
    </button>
  );
}
