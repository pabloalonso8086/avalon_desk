import { useCallback, useEffect, useState } from "react";
import { getProjectTree, toTodoNodes } from "~/lib/api/items";
import type { RepoNames, TodoNode } from "~/lib/api/items";
import { listRepos } from "~/lib/api/repos";
import type { Repo } from "~/lib/api/repos";
import { repoDisplayName } from "~/lib/repoName";
import { ITEMS_CHANGED } from "~/lib/events";

export type ProjectTreeState =
  | { kind: "loading" }
  | { kind: "error"; message: string }
  | { kind: "ready"; projectName: string; items: TodoNode[] };

/**
 * Items of one project, as ToDo nodes. Reloads every time the project view becomes
 * active (to pick up external changes), when `reload` is called (after saving an item)
 * and when items change outside the view (`ITEMS_CHANGED`, e.g. GitHub sync).
 */
export function useProjectTree(projectId: number, active: boolean) {
  const [state, setState] = useState<ProjectTreeState>({ kind: "loading" });
  const [version, setVersion] = useState(0);

  useEffect(() => {
    if (!active) return;
    let cancelled = false;
    // Without the repos the items are still shown, only without repo names.
    const repos = listRepos(projectId).catch(() => [] as Repo[]);
    Promise.all([getProjectTree(projectId), repos])
      .then(([tree, list]) => {
        if (cancelled) return;
        const repoNames: RepoNames = Object.fromEntries(list.map((repo) => [repo.id, repoDisplayName(repo)]));
        setState({ kind: "ready", projectName: tree.project_name, items: toTodoNodes(tree, repoNames) });
      })
      .catch((error: unknown) => {
        if (!cancelled) setState({ kind: "error", message: String(error) });
      });
    return () => {
      cancelled = true;
    };
  }, [projectId, active, version]);

  const reload = useCallback(() => setVersion((value) => value + 1), []);

  useEffect(() => {
    window.addEventListener(ITEMS_CHANGED, reload);
    return () => window.removeEventListener(ITEMS_CHANGED, reload);
  }, [reload]);
  return { state, reload };
}
