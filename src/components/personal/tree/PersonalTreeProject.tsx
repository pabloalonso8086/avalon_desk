import { useState } from "react";
import { TodoItemToggle } from "~/components/main-view/todo/TodoItemToggle";
import type { TodoNode } from "~/lib/api/items";
import type { PersonalProject } from "../usePersonalTree";
import { PersonalTreeList } from "./PersonalTreeList";

/**
 * Root of the Personal tree: one project (its name is user data) with its items below.
 * Clicking its row collapses or expands it; projects are not selected nor edited here
 * (they are edited in Settings).
 */
export function PersonalTreeProject({
  project,
  selectedKey,
  onSelect,
  onEdit,
}: {
  project: PersonalProject;
  selectedKey: string | null;
  onSelect: (item: TodoNode) => void;
  onEdit: (item: TodoNode) => void;
}) {
  const [expanded, setExpanded] = useState(true);
  const hasItems = project.items.length > 0;
  const toggle = () => setExpanded((value) => !value);

  return (
    <li className="personal-tree__item">
      <div className="personal-tree__row personal-tree__row--project" onClick={hasItems ? toggle : undefined}>
        {hasItems ? (
          <TodoItemToggle expanded={expanded} onToggle={toggle} />
        ) : (
          <span className="todo-item__toggle-spacer" />
        )}
        <span className="personal-tree__name" title={project.projectName}>
          {project.projectName}
        </span>
      </div>
      {hasItems && expanded && (
        <PersonalTreeList items={project.items} selectedKey={selectedKey} onSelect={onSelect} onEdit={onEdit} />
      )}
    </li>
  );
}
