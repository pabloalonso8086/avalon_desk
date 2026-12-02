import { invoke, isTauri } from "@tauri-apps/api/core";
import type { ItemRef } from "./items";

/** Notes of an item (`notes/<item_type>_<id>.md`). The empty file is created the first time. Empty outside Tauri. */
export async function openNote(item: ItemRef): Promise<string> {
  if (!isTauri()) return "";
  return invoke<string>("open_note", { kind: item.kind, id: item.id });
}

/** Replaces the notes of an item. */
export async function saveNote(item: ItemRef, content: string): Promise<void> {
  if (!isTauri()) return;
  await invoke("save_note", { kind: item.kind, id: item.id, content });
}

/** Absolute path of the notes file of an item. Creates the empty file if missing. */
export async function notePath(item: ItemRef): Promise<string> {
  return invoke<string>("note_path", { kind: item.kind, id: item.id });
}
