import { invoke, isTauri } from "@tauri-apps/api/core";

/**
 * Git repository. Each one belongs to a single project, from which it is created.
 * `path` is the folder of its local clone.
 */
export type Repo = {
  id: number;
  url: string;
  path: string | null;
  /** GitHub account chosen for the repo. `null`: owner rule or default account. */
  github_account_id: number | null;
};

/** Repos of a project, alphabetically by URL. Empty outside Tauri. */
export async function listRepos(projectId: number): Promise<Repo[]> {
  if (!isTauri()) return [];
  return invoke<Repo[]>("list_repos", { projectId });
}

/**
 * Creates a repo of the project. Fails with `repo_url_exists` (the URL is unique across
 * all projects) or `repo_url_required`.
 */
export async function createRepo(projectId: number, url: string, path: string): Promise<Repo> {
  return invoke<Repo>("create_repo", { projectId, url, path });
}

/** Changes the local path of a repo. */
export async function updateRepoPath(id: number, path: string): Promise<void> {
  return invoke<void>("update_repo_path", { id, path });
}
