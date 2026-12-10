import { ItemTypeIcon } from "~/components/items/ItemTypeIcon";
import { TaskStatusIcon, taskStatusLook } from "~/components/items/TaskStatusIcon";
import { useTranslation } from "~/i18n";
import type { ItemType } from "~/lib/api/items";

/**
 * Type of a ToDo item as its icon, in the color of the type: epic blue, macro orange,
 * task green. The translated type name is its tooltip and accessible name.
 * A task with `status` shows it in its icon (`TaskStatusIcon`): it keeps the type icon
 * and color when it is Done, Published, Deploy Requested or Canceled; otherwise gray
 * `square`, red `square-dashed-x-corner` if Blocked, orange `pause` if Paused. The status
 * name (data, not translated) is added to the tooltip.
 */
export function TodoItemType({ type, status }: { type: ItemType; status?: string }) {
  const t = useTranslation("todoItemType");
  const withStatus = type === "task" && status !== undefined;
  const look = withStatus ? taskStatusLook(status) : "type";
  const className =
    look === "type" ? `todo-item__type todo-item__type--${type}` : `todo-item__type todo-item__type--task-${look}`;
  const label = withStatus ? `${t(type)} · ${status}` : t(type);
  return (
    <span className={className} title={label} role="img" aria-label={label}>
      {withStatus ? <TaskStatusIcon status={status} /> : <ItemTypeIcon type={type} />}
    </span>
  );
}
