import { Channel, invoke, isTauri } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

/** Whether the path is an existing folder. Outside Tauri it cannot be checked, so it is accepted. */
export async function pathExists(path: string): Promise<boolean> {
  if (!isTauri()) return true;
  return invoke<boolean>("path_exists", { path });
}

/** Opens the native folder picker. Returns `null` when cancelled or outside Tauri. */
export async function pickFolder(title: string, defaultPath?: string): Promise<string | null> {
  if (!isTauri()) return null;
  const result = await open({ directory: true, multiple: false, title, defaultPath: defaultPath || undefined });
  return typeof result === "string" ? result : null;
}

/** One entry of a folder, for the file explorer. */
export type DirEntry = {
  name: string;
  /** Full path, used to list the folder when it is expanded. */
  path: string;
  is_dir: boolean;
};

/** Direct children of a folder: folders first, then files, by name. `.git` is hidden. Empty outside Tauri. */
export async function listDir(path: string): Promise<DirEntry[]> {
  if (!isTauri()) return [];
  return invoke<DirEntry[]>("list_dir", { path });
}

/**
 * Watches a folder and its subfolders. `onChange` receives the folders whose contents
 * changed (entries created, deleted or renamed, also from outside the app). Returns a
 * function that stops watching. Does nothing outside Tauri.
 */
export async function watchFolder(path: string, onChange: (dirs: string[]) => void): Promise<() => void> {
  if (!isTauri()) return () => {};
  const channel = new Channel<{ dirs: string[] }>();
  channel.onmessage = (change) => onChange(change.dirs);
  const id = await invoke<number>("explorer_watch", { path, onChange: channel });
  return () => {
    channel.onmessage = () => {};
    void invoke("explorer_unwatch", { id });
  };
}

/** Comparable form of a path: same separator, no trailing separator, case ignored. */
export function pathKey(path: string): string {
  return path.trim().replace(/\\/g, "/").replace(/\/+$/, "").toLowerCase();
}
