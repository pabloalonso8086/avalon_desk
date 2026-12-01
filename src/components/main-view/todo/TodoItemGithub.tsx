import type { TodoGithub } from "~/lib/api/items";
import { TodoItemBranch } from "./TodoItemBranch";
import { TodoItemIssue } from "./TodoItemIssue";
import { TodoItemSpecPending } from "./TodoItemSpecPending";

/**
 * Third line of a macro in the ToDo list: its branch and its issue, each one with its
 * assignees on GitHub (pull request and issue), and a mark when its Faro spec waits
 * for approval. Nothing when the macro has none of them.
 */
export function TodoItemGithub({ github }: { github: TodoGithub }) {
  const { branch, issue, issueAssignees, prAssignees, specPending } = github;
  if (!branch && !issue && !specPending) return null;
  return (
    <div className="todo-item__line todo-item__line--github">
      {branch && <TodoItemBranch name={branch} assignees={prAssignees} />}
      {issue && <TodoItemIssue issue={issue} assignees={issueAssignees} />}
      {specPending && <TodoItemSpecPending />}
    </div>
  );
}
