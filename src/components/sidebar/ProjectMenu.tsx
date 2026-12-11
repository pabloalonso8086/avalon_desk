import { useEffect, useState } from "react";
import IconPickaxe from "~icons/lucide/pickaxe";
import { useTranslation } from "~/i18n";
import { listProjects } from "~/lib/api/projects";
import type { ProjectMenuEntry } from "~/lib/api/projects";
import { PROJECTS_CHANGED } from "~/lib/events";
import { ProjectMenuItem } from "./ProjectMenuItem";

/**
 * Project list inside the sidebar, the "Personal" project first (`listProjects`). Scrolls
 * vertically when it overflows.
 */
export function ProjectMenu() {
  const t = useTranslation("projectMenu");
  const [projects, setProjects] = useState<ProjectMenuEntry[]>([]);

  useEffect(() => {
    let cancelled = false;
    const load = () => {
      listProjects()
        .then((result) => {
          if (!cancelled) setProjects(result);
        })
        .catch((error: unknown) => console.error("Could not load projects", error));
    };
    load();
    // Reload when projects are created or updated (e.g. from Settings > Projects).
    window.addEventListener(PROJECTS_CHANGED, load);
    return () => {
      cancelled = true;
      window.removeEventListener(PROJECTS_CHANGED, load);
    };
  }, []);

  return (
    <div className="project-menu">
      <div className="project-menu__title">
        <IconPickaxe className="project-menu__title-icon" aria-hidden="true" />
        <span className="project-menu__title-text">{t("title")}</span>
      </div>
      <ul className="project-menu__list">
        {projects.length === 0 ? (
          <li className="project-menu__empty">{t("empty")}</li>
        ) : (
          projects.map((project) => <ProjectMenuItem key={project.id} project={project} />)
        )}
      </ul>
    </div>
  );
}
