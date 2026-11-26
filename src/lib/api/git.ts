import { invoke, isTauri } from "@tauri-apps/api/core";

/** Branch of a repo. It can exist locally, in a remote, or in both. */
export type Branch = {
  /** Name without remote prefix (`feat/x`, not `origin/feat/x`). */
  name: string;
  local: boolean;
  remote: boolean;
};

/** Local and remote branches of the repo cloned in `path`, sorted by name. Empty outside Tauri. */
export async function listBranches(path: string): Promise<Branch[]> {
  if (!isTauri()) return [];
  return invoke<Branch[]>("list_branches", { path });
}

/**
 * Branch checked out in `path` (a repo or a folder inside it). `null` when HEAD is
 * detached. Fails outside a git repo. `null` outside Tauri.
 */
export async function currentBranch(path: string): Promise<string | null> {
  if (!isTauri()) return null;
  return invoke<string | null>("current_branch", { path });
}

/** Branches hidden in the item popup when "Hide main branches" is on (General setting). */
export const MAIN_BRANCHES = ["main", "develop", "master"];

/** Whether the branch is one of the main ones (case-insensitive). */
export function isMainBranch(name: string): boolean {
  return MAIN_BRANCHES.includes(name.toLowerCase());
}
