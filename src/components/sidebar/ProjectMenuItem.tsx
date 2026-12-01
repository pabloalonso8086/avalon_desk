import { useCallback, useState } from "react";
import type { MouseEvent } from "react";
import { useMatchRoute, useNavigate } from "@tanstack/react-router";
import type { ContextMenuPoint } from "~/components/context-menu/ContextMenu";
import { useRequestProjectSelection } from "~/components/main-view/CurrentLocationProvider";
import type { ProjectMenuEntry } from "~/lib/api/projects";
import { MenuItem } from "./MenuItem";
import { ProjectContextMenu } from "./ProjectContextMenu";
import { ProjectMenuItemInfo } from "./ProjectMenuItemInfo";

/**
 * One project in the sidebar menu. Its text is the project's own name (user data).
 * Clicking it opens the project view (ToDo + minion) with only that project's items and
 * selects the project itself, as clicking the project in the title bar does. The right
 * button (or the context menu key) opens its own context menu (`ProjectContextMenu`).
 * Two lines: the name, and below it the project info (GitHub icon if it has repos).
 */
export function ProjectMenuItem({ project }: { project: ProjectMenuEntry }) {
  const navigate = useNavigate();
  const matchRoute = useMatchRoute();
  const projectId = String(project.id);
  const active = Boolean(matchRoute({ to: "/projects/$projectId", params: { projectId } }));
  const requestProjectSelection = useRequestProjectSelection();
  const [menuAt, setMenuAt] = useState<ContextMenuPoint | null>(null);
  const closeMenu = useCallback(() => setMenuAt(null), []);

  function open() {
    requestProjectSelection(project.id);
    void navigate({ to: "/projects/$projectId", params: { projectId } });
  }

  function openMenu(event: MouseEvent<HTMLDivElement>) {
    event.preventDefault();
    // From the keyboard there is no pointer: below the entry.
    if (event.clientX === 0 && event.clientY === 0) {
      const box = event.currentTarget.getBoundingClientRect();
      setMenuAt({ x: box.left, y: box.bottom });
    } else {
      setMenuAt({ x: event.clientX, y: event.clientY });
    }
  }

  return (
    <li>
      <MenuItem label={project.name} active={active} onClick={open} onContextMenu={openMenu}>
        <ProjectMenuItemInfo project={project} />
      </MenuItem>
      {menuAt && <ProjectContextMenu project={project} at={menuAt} onClose={closeMenu} />}
    </li>
  );
}
