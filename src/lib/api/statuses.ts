import { invoke, isTauri } from "@tauri-apps/api/core";

/** Status of an item. Its name comes from the database and is never translated. */
export type Status = {
  id: number;
  name: string;
  /** What the status means. Stored in the database, never translated; editable in Settings. */
  description: string;
  priority: number;
  /** Place in the life cycle of a change (Triage first, Canceled last). */
  position: number;
};

/** Status assigned to new items. */
export const DEFAULT_STATUS_NAME = "Triage";

/** All statuses, in life-cycle order (`position`). Empty outside Tauri. */
export async function listStatuses(): Promise<Status[]> {
  if (!isTauri()) return [];
  return invoke<Status[]>("list_statuses");
}

/** Changes the description of a status (the only editable field) and returns the status. */
export async function updateStatusDescription(id: number, description: string): Promise<Status> {
  return invoke<Status>("update_status_description", { id, description });
}
