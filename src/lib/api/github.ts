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

/**
 * Synchronizes the GitHub repos of a project now. With `updateLocal` (*Refresh*) it also
 * updates their local clones from the remotes (fetch + fast-forward). Nothing outside Tauri.
 */
export async function syncGithub(projectId: number, updateLocal = false): Promise<void> {
  if (!isTauri()) return;
  await invoke("github_sync", { projectId, updateLocal });
}

/** Result of the last synchronization of a project. `error` null: it went well. */
export type GithubSyncResult = { project_id: number; error: string | null };

/** Synchronization state of every project, kept by the backend. */
export type GithubSyncState = { syncing: number[]; results: GithubSyncResult[] };

/**
 * Current synchronization state. Asked when the app starts, because the startup sync may
 * end before the events are listened to. Outside Tauri, nothing synchronized.
 */
export async function getGithubSyncState(): Promise<GithubSyncState> {
  if (!isTauri()) return { syncing: [], results: [] };
  return invoke<GithubSyncState>("github_sync_state");
}

/** Listens to a synchronization event. Outside Tauri it never fires. */
export async function onGithubSync(
  event: typeof GITHUB_SYNC_STARTED | typeof GITHUB_SYNC_FINISHED,
  handler: (payload: GithubSyncEvent) => void,
): Promise<UnlistenFn> {
  if (!isTauri()) return () => {};
  return listen<GithubSyncEvent>(event, (message) => handler(message.payload));
}
