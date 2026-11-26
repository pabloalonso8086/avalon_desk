import type { ProjectMenuEntry } from "~/lib/api/projects";
import { GithubSyncButton } from "./GithubSyncButton";

/**
 * Second line of a sidebar project: for now, only the GitHub icon when the project has
 * repositories (pressing it synchronizes the project). Left-aligned.
 */
export function ProjectMenuItemInfo({ project }: { project: ProjectMenuEntry }) {
  return <div className="project-menu-item__info">{project.has_repos && <GithubSyncButton projectId={project.id} />}</div>;
}
