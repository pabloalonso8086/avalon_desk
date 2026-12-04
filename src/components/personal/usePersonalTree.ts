import { useCallback, useEffect, useState } from "react";
import { getProjectTree, toTodoNodes } from "~/lib/api/items";
import type { RepoNames, TodoNode } from "~/lib/api/items";
import { listProjects } from "~/lib/api/projects";
import { listRepos } from "~/lib/api/repos";
import type { Repo } from "~/lib/api/repos";
import { ITEMS_CHANGED, PROJECTS_CHANGED } from "~/lib/events";
import { repoDisplayName } from "~/lib/repoName";

/** One project of the Personal view, with its items as ToDo nodes. */
export type PersonalProject = { projectId: number; projectName: string; items: TodoNode[] };

export type PersonalTreeState =
  | { kind: "loading" }
  | { kind: "error"; message: string }
  | { kind: "ready"; projects: PersonalProject[] };

/** Item of the Personal view and the project it belongs to (the item popup needs it). */
export type PersonalItem = { projectId: number; node: TodoNode };

async function loadProject(projectId: number, projectName: string): Promise<PersonalProject> {
  // Without the repos the items are still shown, only without repo names.
  const repos = listRepos(projectId).catch(() => [] as Repo[]);
  const [tree, list] = await Promise.all([getProjectTree(projectId), repos]);
  const repoNames: RepoNames = Object.fromEntries(list.map((repo) => [repo.id, repoDisplayName(repo)]));
  return { projectId, projectName, items: toTodoNodes(tree, repoNames) };
}

/**
 * Items of every project, as ToDo nodes grouped by project (in the order of the sidebar).
 * Loads when mounted, when `reload` is called (after saving an item) and when items or
 * projects change outside the view (`ITEMS_CHANGED`, `PROJECTS_CHANGED`).
 */
export function usePersonalTree() {
  const [state, setState] = useState<PersonalTreeState>({ kind: "loading" });
  const [version, setVersion] = useState(0);

  useEffect(() => {
    let cancelled = false;
    listProjects()
      .then((projects) => Promise.all(projects.map((project) => loadProject(project.id, project.name))))
      .then((projects) => {
        if (!cancelled) setState({ kind: "ready", projects });
      })
      .catch((error: unknown) => {
        if (!cancelled) setState({ kind: "error", message: String(error) });
      });
    return () => {
      cancelled = true;
    };
  }, [version]);

  const reload = useCallback(() => setVersion((value) => value + 1), []);

  useEffect(() => {
    window.addEventListener(ITEMS_CHANGED, reload);
    window.addEventListener(PROJECTS_CHANGED, reload);
    return () => {
      window.removeEventListener(ITEMS_CHANGED, reload);
      window.removeEventListener(PROJECTS_CHANGED, reload);
    };
  }, [reload]);

  return { state, reload };
}

function collect(projectId: number, nodes: TodoNode[], into: PersonalItem[]): void {
  for (const node of nodes) {
    into.push({ projectId, node });
    collect(projectId, node.children, into);
  }
}

/** Every item of every project, at any level. */
export function allPersonalItems(projects: PersonalProject[]): PersonalItem[] {
  const items: PersonalItem[] = [];
  for (const project of projects) collect(project.projectId, project.items, items);
  return items;
}

/** Item with that key in any project, or null. Keys are unique across projects. */
export function findPersonalItem(projects: PersonalProject[], key: string): PersonalItem | null {
  return allPersonalItems(projects).find((item) => item.node.key === key) ?? null;
}
