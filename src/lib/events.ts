/** Window event fired when projects are created or updated, so menus can reload. */
export const PROJECTS_CHANGED = "avalon:projects-changed";

export function notifyProjectsChanged(): void {
  window.dispatchEvent(new Event(PROJECTS_CHANGED));
}

/** Window event fired when items change outside the view (e.g. GitHub sync), so views reload them. */
export const ITEMS_CHANGED = "avalon:items-changed";

export function notifyItemsChanged(): void {
  window.dispatchEvent(new Event(ITEMS_CHANGED));
}

/**
 * Window event fired when the contents of folders shown in the file explorer change.
 * `detail` holds the changed folders, as `pathKey` values.
 */
export const EXPLORER_CHANGED = "avalon:explorer-changed";

export function notifyExplorerChanged(dirKeys: string[]): void {
  window.dispatchEvent(new CustomEvent<string[]>(EXPLORER_CHANGED, { detail: dirKeys }));
}
