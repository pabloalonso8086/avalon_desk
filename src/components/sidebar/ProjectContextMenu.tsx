import { useEffect, useState } from "react";
import { ContextMenu } from "~/components/context-menu/ContextMenu";
import type { ContextMenuPoint } from "~/components/context-menu/ContextMenu";
import { ContextMenuItem } from "~/components/context-menu/ContextMenuItem";
import { ContextMenuSeparator } from "~/components/context-menu/ContextMenuSeparator";
import { useGithubSync } from "~/components/github/GithubSyncProvider";
import { useTranslation } from "~/i18n";
import type { ProjectMenuEntry } from "~/lib/api/projects";
import { listRepos } from "~/lib/api/repos";
import type { Repo } from "~/lib/api/repos";
import { ProjectRepoTerminalItem } from "./ProjectRepoTerminalItem";
import { RefreshIcon } from "./RefreshIcon";

/**
 * Context menu of a sidebar project:
 * 1. *Refresh*: synchronizes the project from its GitHub repos to Avalon and updates their
 *    local clones from the remotes (disabled without repos or while synchronizing).
 * 2. One option per repo of the project, that opens a terminal in its folder
 *    (`ProjectRepoTerminalItem`). Loaded when the menu opens; none without repos.
 */
export function ProjectContextMenu({
  project,
  at,
  onClose,
}: {
  project: ProjectMenuEntry;
  at: ContextMenuPoint;
  onClose: () => void;
}) {
  const t = useTranslation("projectContextMenu");
  const { syncing, sync } = useGithubSync();
  const [repos, setRepos] = useState<Repo[]>([]);

  useEffect(() => {
    let active = true;
    listRepos(project.id)
      .then((list) => {
        if (active) setRepos(list);
      })
      .catch((error: unknown) => console.error("Could not load the repos of the project", error));
    return () => {
      active = false;
    };
  }, [project.id]);

  return (
    <ContextMenu at={at} label={t("label")} onClose={onClose}>
      <ContextMenuItem
        label={t("refresh")}
        icon={<RefreshIcon />}
        disabled={!project.has_repos || syncing.has(project.id)}
        onSelect={() => sync(project.id, true)}
        onClose={onClose}
      />
      {repos.length > 0 && <ContextMenuSeparator />}
      {repos.map((repo) => (
        <ProjectRepoTerminalItem key={repo.id} projectId={project.id} repo={repo} onClose={onClose} />
      ))}
    </ContextMenu>
  );
}
