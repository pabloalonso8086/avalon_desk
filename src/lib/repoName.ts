/**
 * Short name of a repo: the last part of its URL without `.git`.
 * `https://github.com/org/avalon.git` and `git@github.com:org/avalon.git` → `avalon`.
 */
export function repoName(url: string): string {
  const last = url.trim().replace(/[\\/]+$/, "").split(/[\\/:]/).pop() ?? "";
  return last.replace(/\.git$/i, "");
}

/**
 * Whether the URL is of a github.com repo (same forms the backend accepts):
 * `https://github.com/o/r(.git)`, `git@github.com:o/r.git`, `ssh://git@github.com/o/r.git`.
 */
export function isGithubUrl(url: string): boolean {
  return /^(https?:\/\/github\.com\/|git@github\.com:|ssh:\/\/git@github\.com\/)[^/]+\/[^/]+?\/?$/i.test(url.trim());
}

/**
 * Name shown for a repo (terminals, ToDo): `repoName` of its URL or, if that is empty,
 * the name of its folder.
 */
export function repoDisplayName(repo: { url: string; path: string | null }): string {
  return repoName(repo.url) || (repo.path ? folderName(repo.path) : "");
}

/** Last segment of a folder path, for either separator. */
export function folderName(path: string): string {
  const parts = path.split(/[\\/]/).filter(Boolean);
  return parts[parts.length - 1] ?? path;
}
