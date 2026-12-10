import IconPause from "~icons/lucide/pause";
import IconSquare from "~icons/lucide/square";
import IconSquareCheckBig from "~icons/lucide/square-check-big";
import IconSquareDashedXCorner from "~icons/lucide/square-dashed-x-corner";

/** Statuses whose tasks keep the icon of the type (`square-check-big`, in the task color). */
const KEEP_TYPE_ICON = new Set(["Done", "Published", "Deploy Requested", "Canceled"]);

/** Look of a task icon for its status (names as in the `statuses` table, not translated). */
export type TaskStatusLook = "type" | "pending" | "blocked" | "paused";

export function taskStatusLook(status: string): TaskStatusLook {
  if (KEEP_TYPE_ICON.has(status)) return "type";
  if (status === "Blocked") return "blocked";
  if (status === "Paused") return "paused";
  return "pending";
}

const ICONS = {
  type: IconSquareCheckBig,
  pending: IconSquare,
  blocked: IconSquareDashedXCorner,
  paused: IconPause,
} as const;

/**
 * Icon of a task by its status (Lucide), decorative:
 * - Done, Published, Deploy Requested, Canceled: `square-check-big`, as the task type.
 * - Blocked: `square-dashed-x-corner`. Paused: `pause`.
 * - Any other status: `square`.
 * The color is given by the parent (`taskStatusLook`).
 */
export function TaskStatusIcon({ status }: { status: string }) {
  const Icon = ICONS[taskStatusLook(status)];
  return <Icon aria-hidden="true" />;
}
