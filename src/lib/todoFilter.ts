import type { TodoNode } from "~/lib/api/items";

/**
 * Items of one repo: its macros with their tasks, and the epics that hold any of them
 * (only with those). Epics have no repo of their own; tasks use their macro's.
 */
export function filterTodoByRepo(items: TodoNode[], repoId: number): TodoNode[] {
  const result: TodoNode[] = [];
  for (const item of items) {
    if (item.type === "epic") {
      const children = filterTodoByRepo(item.children, repoId);
      if (children.length > 0) result.push({ ...item, children });
    } else if (item.repo_id === repoId) {
      result.push(item);
    }
  }
  return result;
}

/** First macro whose branch is `branch`, at any level. */
export function findMacroByBranch(items: TodoNode[], branch: string): TodoNode | null {
  for (const item of items) {
    if (item.type === "macro" && item.github?.branch === branch) return item;
    const found = findMacroByBranch(item.children, branch);
    if (found) return found;
  }
  return null;
}
