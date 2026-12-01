import IconIssues from "~icons/codicon/issues";
import { useTranslation } from "~/i18n";
import { TodoItemAssignees } from "./TodoItemAssignees";

/** `#N` of an issue stored as `#N`, `N` or its URL; other texts are shown as they are. */
function issueLabel(issue: string): string {
  const text = issue.trim();
  const match = /(?:\/issues\/|^#?)(\d+)\/?$/.exec(text);
  return match ? `#${match[1]}` : text;
}

/** Issue of a macro (codicon `issues`) with its number, and its assignees. */
export function TodoItemIssue({ issue, assignees }: { issue: string; assignees: string[] }) {
  const t = useTranslation("todoItemIssue");
  const label = issueLabel(issue);
  return (
    <span className="todo-item__github todo-item__github--issue" title={`${t("label")} ${label}`}>
      <IconIssues className="todo-item__github-icon" aria-label={t("label")} role="img" />
      <span className="todo-item__github-text">{label}</span>
      <TodoItemAssignees logins={assignees} />
    </span>
  );
}
