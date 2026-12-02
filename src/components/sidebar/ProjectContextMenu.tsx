import { ContextMenu } from "~/components/context-menu/ContextMenu";
import type { ContextMenuPoint } from "~/components/context-menu/ContextMenu";
import { ContextMenuItem } from "~/components/context-menu/ContextMenuItem";
import { useGithubSync } from "~/components/github/GithubSyncProvider";
import { useTranslation } from "~/i18n";
import type { ProjectMenuEntry } from "~/lib/api/projects";
import { RefreshIcon } from "./RefreshIcon";

/**
 * Context menu of a sidebar project. For now only *Refresh*: synchronizes the project
 * from its GitHub repos to Avalon and updates their local clones from the remotes
 * (disabled without repos or while synchronizing).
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

  return (
    <ContextMenu at={at} label={t("label")} onClose={onClose}>
      <ContextMenuItem
        label={t("refresh")}
        icon={<RefreshIcon />}
        disabled={!project.has_repos || syncing.has(project.id)}
        onSelect={() => sync(project.id, true)}
        onClose={onClose}
      />
    </ContextMenu>
  );
}
