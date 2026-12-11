import type { ProjectMenuEntry } from "~/lib/api/projects";
import { GithubSyncButton } from "./GithubSyncButton";
import { GitlabStatusIcon } from "./GitlabStatusIcon";

/**
 * Second line of a sidebar project: the icon of each service its repositories are on.
 * GitHub (pressing it synchronizes the project) and GitLab (no synchronization yet).
 * Left-aligned.
 */
export function ProjectMenuItemInfo({ project }: { project: ProjectMenuEntry }) {
  return (
    <div className="project-menu-item__info">
      {project.has_github && <GithubSyncButton projectId={project.id} />}
      {project.has_gitlab && <GitlabStatusIcon />}
    </div>
  );
}
