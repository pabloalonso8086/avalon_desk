import { invoke, isTauri } from "@tauri-apps/api/core";

/** What a repo can be in a workspace (`ROLES` in `db/repos.rs`). */
export const REPO_ROLES = ["frontend", "api", "docs", "architecture", "ui-lib", "tests", "other"] as const;
export type RepoRole = (typeof REPO_ROLES)[number];

/**
 * Git repository. It has a primary project, from which it is created and where its
 * GitHub branches and issues are imported; other projects can use it too (their
 * workspace). `path` is the folder of its local clone.
 */
export type Repo = {
  id: number;
  url: string;
  path: string | null;
  /** GitHub account chosen for the repo. `null`: owner rule or default account. */
  github_account_id: number | null;
  /** Primary project. Another value means the repo was added from that project. */
  project_id: number;
  /** What the repo is. `null`: not given. */
  role: RepoRole | null;
  /** What to look for in the repo, written by the user. `null`: not given. */
  description: string | null;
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

/** A repo of another project that a project can add, with its primary project's name. */
export type LinkableRepo = { id: number; url: string; project_name: string };

/** Repos of other projects that the project does not use yet. Empty outside Tauri. */
export async function listLinkableRepos(projectId: number): Promise<LinkableRepo[]> {
  if (!isTauri()) return [];
  return invoke<LinkableRepo[]>("list_linkable_repos", { projectId });
}

/** Adds an existing repo of another project to the project. Fails with `repo_already_in_project`. */
export async function linkRepo(projectId: number, repoId: number): Promise<void> {
  return invoke<void>("link_repo", { projectId, repoId });
}

/**
 * Removes a repo added to the project. Fails with `repo_primary_project` (it is the
 * project's own) or `repo_in_use` (macros of the project use it).
 */
export async function unlinkRepo(projectId: number, repoId: number): Promise<void> {
  return invoke<void>("unlink_repo", { projectId, repoId });
}

/** Changes the role and the description of a repo. Blank texts are cleared. */
export async function updateRepoDetails(id: number, role: RepoRole | null, description: string): Promise<void> {
  return invoke<void>("update_repo_details", { id, role, description });
}
