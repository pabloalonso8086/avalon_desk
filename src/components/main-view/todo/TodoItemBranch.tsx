import IconBranch from "~icons/codicon/git-branch";
import { useTranslation } from "~/i18n";
import { TodoItemAssignees } from "./TodoItemAssignees";

/** Branch of a macro (codicon `git-branch`) and the assignees of its open pull request. */
export function TodoItemBranch({ name, assignees }: { name: string; assignees: string[] }) {
  const t = useTranslation("todoItemBranch");
  return (
    <span className="todo-item__github todo-item__github--branch" title={`${t("label")}: ${name}`}>
      <IconBranch className="todo-item__github-icon" aria-label={t("label")} role="img" />
      <span className="todo-item__github-text">{name}</span>
      <TodoItemAssignees logins={assignees} />
    </span>
  );
}
