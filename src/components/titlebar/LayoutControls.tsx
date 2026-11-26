import { useMatchRoute } from "@tanstack/react-router";
import { useTranslation } from "~/i18n";
import { ExplorerPanelToggle } from "./ExplorerPanelToggle";
import { TodoPanelToggle } from "./TodoPanelToggle";

/** Buttons that show or hide the side columns of the project view. Only shown in a project view. */
export function LayoutControls() {
  const t = useTranslation("layoutControls");
  const matchRoute = useMatchRoute();
  if (!matchRoute({ to: "/projects/$projectId" })) return null;
  return (
    <div className="layout-controls" role="group" aria-label={t("label")}>
      <TodoPanelToggle />
      <ExplorerPanelToggle />
    </div>
  );
}
