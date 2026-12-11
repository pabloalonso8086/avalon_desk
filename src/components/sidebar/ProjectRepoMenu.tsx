import { useCurrentLocation } from "~/components/main-view/CurrentLocationProvider";
import { ProjectRepoMenuItem } from "./ProjectRepoMenuItem";
import { useProjectRepos } from "./useProjectRepos";

/** Repos of the project open in the sidebar, below its entry. Nothing without repos. */
export function ProjectRepoMenu({ projectId }: { projectId: number }) {
  const repos = useProjectRepos(projectId);
  const location = useCurrentLocation();
  const filteredRepo = location?.projectId === projectId ? location.repoId : null;

  if (repos.length === 0) return null;
  return (
    <ul className="project-repo-menu">
      {repos.map((repo) => (
        <ProjectRepoMenuItem key={repo.id} projectId={projectId} repo={repo} active={repo.id === filteredRepo} />
      ))}
    </ul>
  );
}
