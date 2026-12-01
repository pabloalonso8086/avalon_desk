import { useTranslation } from "~/i18n";

/** GitHub logins assigned to an issue or pull request, as `@login`. Nothing if none. */
export function TodoItemAssignees({ logins }: { logins: string[] }) {
  const t = useTranslation("todoItemAssignees");
  if (logins.length === 0) return null;
  const text = logins.map((login) => `@${login}`).join(", ");
  return (
    <span className="todo-item__assignees" title={`${t("label")}: ${text}`}>
      {text}
    </span>
  );
}
