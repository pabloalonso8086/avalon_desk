import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { UnlistenFn } from "@tauri-apps/api/event";

/** Task of a macro. It inherits branch and issue from its macro. */
export type TaskNode = {
  id: number;
  name: string;
  slug: string;
  status_id: number;
  status_name: string;
  deadline: number | null;
};

/** Macro, inside an epic or directly under the project, with its tasks. */
export type MacroNode = {
  id: number;
  name: string;
  slug: string;
  status_id: number;
  status_name: string;
  deadline: number | null;
  branch: string | null;
  issue: string | null;
  repo_id: number | null;
  /** Local folder of its repo. Null without repo or without path. */
  repo_path: string | null;
  /** Logins assigned to its GitHub issue. */
  issue_assignees: string[];
  /** Logins assigned to the open pull request of its branch. */
  pr_assignees: string[];
  /** Its Faro spec is a draft, waiting for approval. */
  spec_pending: boolean;
  tasks: TaskNode[];
};

/** Epic of the project, with its macros. It groups changes of several repos: no repo of its own. */
export type EpicNode = {
  id: number;
  name: string;
  slug: string;
  status_id: number;
  status_name: string;
  deadline: number | null;
  macros: MacroNode[];
};

/** Items of one project: its epics and the macros that hang directly from it. */
export type ProjectTree = {
  project_id: number;
  /** Shown in the title bar, as the first part of the current location. */
  project_name: string;
  epics: EpicNode[];
  macros: MacroNode[];
};

export type ItemType = "epic" | "macro" | "task";

/** Any item of the ToDo list, with its lower items nested. */
export type TodoNode = {
  /** Unique across types (ids repeat between tables). */
  key: string;
  type: ItemType;
  id: number;
  /** Project the item belongs to. */
  project_id: number;
  name: string;
  /** Slug of the item (e.g. the Faro change of a macro). */
  slug: string;
  status_name: string;
  /** Deadline in Unix seconds (local midnight). Null without deadline. */
  deadline: number | null;
  /** Repo of the item. Epics have none; tasks use their macro's. */
  repo_id: number | null;
  /** Local folder of that repo. Null without repo or without path. */
  repo_path: string | null;
  /** Name of that repo, as its terminal shows it. Null without repo. */
  repo_name: string | null;
  /** What the item is on GitHub. Only macros have it (tasks share their macro's). */
  github: TodoGithub | null;
  children: TodoNode[];
};

/** Branch and issue of a macro, with their assignees on GitHub. */
export type TodoGithub = {
  branch: string | null;
  issue: string | null;
  issueAssignees: string[];
  prAssignees: string[];
  specPending: boolean;
};

/** Name of each repo of the project, by id (see `repoDisplayName`). */
export type RepoNames = Record<number, string>;

function nameOf(repoNames: RepoNames, repoId: number | null): string | null {
  return repoId === null ? null : repoNames[repoId] || null;
}

/** Epics, macros and tasks of the project, and only those. Empty outside Tauri. */
export async function getProjectTree(projectId: number): Promise<ProjectTree> {
  if (!isTauri()) return { project_id: projectId, project_name: "", epics: [], macros: [] };
  return invoke<ProjectTree>("get_project_tree", { projectId });
}

function taskNode(task: TaskNode, macro: MacroNode, projectId: number, repoNames: RepoNames): TodoNode {
  return {
    key: `task_${task.id}`,
    type: "task",
    id: task.id,
    project_id: projectId,
    name: task.name,
    slug: task.slug,
    status_name: task.status_name,
    deadline: task.deadline,
    repo_id: macro.repo_id,
    repo_path: macro.repo_path,
    repo_name: nameOf(repoNames, macro.repo_id),
    github: null,
    children: [],
  };
}

function macroNode(macro: MacroNode, projectId: number, repoNames: RepoNames): TodoNode {
  return {
    key: `macro_${macro.id}`,
    type: "macro",
    id: macro.id,
    project_id: projectId,
    name: macro.name,
    slug: macro.slug,
    status_name: macro.status_name,
    deadline: macro.deadline,
    repo_id: macro.repo_id,
    repo_path: macro.repo_path,
    repo_name: nameOf(repoNames, macro.repo_id),
    github: {
      branch: macro.branch,
      issue: macro.issue,
      issueAssignees: macro.issue_assignees,
      prAssignees: macro.pr_assignees,
      specPending: macro.spec_pending,
    },
    children: macro.tasks.map((task) => taskNode(task, macro, projectId, repoNames)),
  };
}

function epicNode(epic: EpicNode, projectId: number, repoNames: RepoNames): TodoNode {
  return {
    key: `epic_${epic.id}`,
    type: "epic",
    id: epic.id,
    project_id: projectId,
    name: epic.name,
    slug: epic.slug,
    status_name: epic.status_name,
    deadline: epic.deadline,
    repo_id: null,
    repo_path: null,
    repo_name: null,
    github: null,
    children: epic.macros.map((macro) => macroNode(macro, projectId, repoNames)),
  };
}

/** Top level of the ToDo list: epics first, then the macros without epic. */
export function toTodoNodes(tree: ProjectTree, repoNames: RepoNames = {}): TodoNode[] {
  return [
    ...tree.epics.map((epic) => epicNode(epic, tree.project_id, repoNames)),
    ...tree.macros.map((macro) => macroNode(macro, tree.project_id, repoNames)),
  ];
}

/** Item with that key at any level, or null if it is not in the list. */
export function findTodoNode(items: TodoNode[], key: string): TodoNode | null {
  for (const item of items) {
    if (item.key === key) return item;
    const found = findTodoNode(item.children, key);
    if (found) return found;
  }
  return null;
}

/** Item with that key and its upper items, from the top level down to it. Empty if not found. */
export function findTodoPath(items: TodoNode[], key: string): TodoNode[] {
  for (const item of items) {
    if (item.key === key) return [item];
    const path = findTodoPath(item.children, key);
    if (path.length > 0) return [item, ...path];
  }
  return [];
}

/** Any level of the hierarchy, including projects. */
export type ItemKind = "project" | ItemType;

/** One item: its type and its id (ids repeat between tables). */
export type ItemRef = { kind: ItemKind; id: number };

/** Full epic, macro or task, for the item popup. Dates are Unix seconds. */
export type ItemDetail = {
  kind: ItemType;
  id: number;
  name: string;
  slug: string;
  status_id: number;
  created_at: number;
  updated_at: number;
  closed_at: number | null;
  deadline: number | null;
  /** Epics and macros. Always null for tasks: they use their macro's. */
  repo_id: number | null;
  /** Macros only. */
  branch: string | null;
  /** Macros only. */
  issue: string | null;
  /** Project the item belongs to, directly or through its parents. */
  project_id: number;
  /** Macros only: their epic (null when they hang directly from the project). */
  epic_id: number | null;
  /** Macros only: name of that epic. */
  epic_name: string | null;
  /** Whether it has lower items. Changing its status then asks for confirmation. */
  has_children: boolean;
};

/** Data sent by the item popup. Fields that the type does not have are ignored. */
export type ItemInput = {
  name: string;
  slug: string;
  status_id: number | null;
  deadline: number | null;
  repo_id: number | null;
  branch: string | null;
  issue: string | null;
};

export async function getItem(kind: ItemType, id: number): Promise<ItemDetail> {
  return invoke<ItemDetail>("get_item", { kind, id });
}

/**
 * Creates an epic (in a project), a macro (in a project or an epic) or a task (in a macro).
 * Its status propagates up. Fails with `item_name_required`, `item_invalid_parent` or
 * `macro_branch_requires_repo`.
 */
export async function createItem(kind: ItemType, parent: ItemRef, input: ItemInput): Promise<ItemDetail> {
  return invoke<ItemDetail>("create_item", { kind, parent, input });
}

/** Updates an epic, macro or task. A new status propagates down and up. */
export async function updateItem(kind: ItemType, id: number, input: ItemInput): Promise<ItemDetail> {
  return invoke<ItemDetail>("update_item", { kind, id, input });
}

/**
 * Moves a macro (with its tasks) into an epic of the same project. The statuses of the
 * new and old parents are recalculated. Fails with `item_move_other_project`.
 */
export async function moveMacroToEpic(macroId: number, epicId: number): Promise<ItemDetail> {
  return invoke<ItemDetail>("move_macro_to_epic", { macroId, epicId });
}

/**
 * Moves a task into a macro of the same project. The statuses of the new and old macros
 * are recalculated. Fails with `item_move_other_project`, or `item_move_other_repo` for a
 * task of a GitHub issue moved to a macro of another repo.
 */
export async function moveTaskToMacro(taskId: number, macroId: number): Promise<ItemDetail> {
  return invoke<ItemDetail>("move_task_to_macro", { taskId, macroId });
}

/** Creates an epic in the project of the macro and puts the macro inside it. Returns the epic. */
export async function createEpicForMacro(macroId: number, input: ItemInput): Promise<ItemDetail> {
  return invoke<ItemDetail>("create_epic_for_macro", { macroId, input });
}

/** Backend event: macro `from` was merged into `into` (and deleted), notes included. */
export const MACROS_MERGED = "macros-merged";
/** Backend event: a macro got a branch or an issue from its terminal. */
export const MACRO_LINKED = "macro-linked";

export type MacrosMerged = { from: number; into: number };

/** Listens to the merges of macros. Outside Tauri it never fires. */
export async function onMacrosMerged(handler: (merged: MacrosMerged) => void): Promise<UnlistenFn> {
  if (!isTauri()) return () => {};
  return listen<MacrosMerged>(MACROS_MERGED, (message) => handler(message.payload));
}

/** Listens to the branches and issues linked to macros from their terminals. */
export async function onMacroLinked(handler: () => void): Promise<UnlistenFn> {
  if (!isTauri()) return () => {};
  return listen(MACRO_LINKED, () => handler());
}

/** Backend event: the Avalon MCP (Claude Code) created or changed items. */
export const ITEMS_CHANGED = "items-changed";

/** Listens to the items created or changed from the Avalon MCP. */
export async function onItemsChanged(handler: () => void): Promise<UnlistenFn> {
  if (!isTauri()) return () => {};
  return listen(ITEMS_CHANGED, () => handler());
}
