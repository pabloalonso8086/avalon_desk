import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { UnlistenFn } from "@tauri-apps/api/event";

/** Backend events of the GitHub synchronization (`github_sync.rs`). */
export const GITHUB_SYNC_STARTED = "github-sync-started";
export const GITHUB_SYNC_FINISHED = "github-sync-finished";

/** Error code when the `gh` CLI is not installed. */
export const ERROR_GH_NOT_FOUND = "github_gh_not_found";

export type GithubSyncError = { project_id: number; message: string };

/** Payload of both events. `errors` is only filled when it finishes. */
export type GithubSyncEvent = { project_ids: number[]; errors: GithubSyncError[] };

/** Synchronizes the GitHub repos of a project now. Nothing outside Tauri. */
export async function syncGithub(projectId: number): Promise<void> {
  if (!isTauri()) return;
  await invoke("github_sync", { projectId });
}

/** Listens to a synchronization event. Outside Tauri it never fires. */
export async function onGithubSync(
  event: typeof GITHUB_SYNC_STARTED | typeof GITHUB_SYNC_FINISHED,
  handler: (payload: GithubSyncEvent) => void,
): Promise<UnlistenFn> {
  if (!isTauri()) return () => {};
  return listen<GithubSyncEvent>(event, (message) => handler(message.payload));
}
