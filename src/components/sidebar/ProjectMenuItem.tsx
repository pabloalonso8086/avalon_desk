import { useMatchRoute, useNavigate } from "@tanstack/react-router";
import { useRequestProjectSelection } from "~/components/main-view/CurrentLocationProvider";
import type { ProjectMenuEntry } from "~/lib/api/projects";
import { MenuItem } from "./MenuItem";
import { ProjectMenuItemInfo } from "./ProjectMenuItemInfo";

/**
 * One project in the sidebar menu. Its text is the project's own name (user data).
 * Clicking it opens the project view (ToDo + minion) with only that project's items and
 * selects the project itself, as clicking the project in the title bar does.
 * Two lines: the name, and below it the project info (GitHub icon if it has repos).
 */
export function ProjectMenuItem({ project }: { project: ProjectMenuEntry }) {
  const navigate = useNavigate();
  const matchRoute = useMatchRoute();
  const projectId = String(project.id);
  const active = Boolean(matchRoute({ to: "/projects/$projectId", params: { projectId } }));
  const requestProjectSelection = useRequestProjectSelection();

  function open() {
    requestProjectSelection(project.id);
    void navigate({ to: "/projects/$projectId", params: { projectId } });
  }

  return (
    <li>
      <MenuItem
        label={project.name}
        active={active}
        onClick={open}
      >
        <ProjectMenuItemInfo project={project} />
      </MenuItem>
    </li>
  );
}
