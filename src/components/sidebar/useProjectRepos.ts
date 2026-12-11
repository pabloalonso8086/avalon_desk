import { useEffect, useState } from "react";
import { listRepos } from "~/lib/api/repos";
import type { Repo } from "~/lib/api/repos";
import { PROJECTS_CHANGED } from "~/lib/events";

/**
 * Repos of a project, loaded while `enabled`. Reloaded when projects or their repos change
 * (`avalon:projects-changed`).
 */
export function useProjectRepos(projectId: number, enabled = true): Repo[] {
  const [repos, setRepos] = useState<Repo[]>([]);

  useEffect(() => {
    if (!enabled) return;
    let alive = true;
    const load = () => {
      listRepos(projectId)
        .then((list) => {
          if (alive) setRepos(list);
        })
        .catch((error: unknown) => console.error("Could not load the repos of the project", error));
    };
    load();
    window.addEventListener(PROJECTS_CHANGED, load);
    return () => {
      alive = false;
      window.removeEventListener(PROJECTS_CHANGED, load);
    };
  }, [projectId, enabled]);

  return repos;
}
