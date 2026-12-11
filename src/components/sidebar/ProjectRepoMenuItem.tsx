import { useRequestProjectSelection } from "~/components/main-view/CurrentLocationProvider";
import { RepoTerminalIcon } from "~/components/terminals/RepoTerminalIcon";
import { useTerminals } from "~/components/terminals/TerminalsProvider";
import { useRepoTerminalStatus } from "~/components/terminals/useRepoTerminalStatus";
import type { Repo } from "~/lib/api/repos";
import { repoDisplayName } from "~/lib/repoName";
import { MenuItem } from "./MenuItem";
import { RepoTerminalButton } from "./RepoTerminalButton";

/**
 * One repo of the project open in the sidebar (its name: user data). The terminal icon
 * tells, as in the project context menu, whether a terminal can be opened in it, and the
 * "+" at the right (`RepoTerminalButton`) opens it. Clicking
 * it shows only its items in the ToDo, selects the macro of the branch checked out in its
 * folder and shows its terminal, if it has one. Marked while the ToDo shows only its items.
 */
export function ProjectRepoMenuItem({ projectId, repo, active }: { projectId: number; repo: Repo; active: boolean }) {
  const requestSelection = useRequestProjectSelection();
  const { terminals, show } = useTerminals();
  const status = useRepoTerminalStatus(repo);

  function select() {
    requestSelection(projectId, { id: repo.id, path: repo.path });
    if (terminals.some((session) => session.repoId === repo.id)) show(projectId, repo.id);
  }

  return (
    <li className="project-repo-menu-item">
      <MenuItem
        label={repoDisplayName(repo)}
        active={active}
        onClick={select}
        icon={<RepoTerminalIcon status={status} className="menu-item__icon" />}
        trailing={<RepoTerminalButton projectId={projectId} repo={repo} />}
      />
    </li>
  );
}
