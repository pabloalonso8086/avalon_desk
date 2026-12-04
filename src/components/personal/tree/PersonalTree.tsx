import { useTranslation } from "~/i18n";
import type { TodoNode } from "~/lib/api/items";
import type { PersonalTreeState } from "../usePersonalTree";
import { PersonalTreeProject } from "./PersonalTreeProject";

/**
 * Left column of the Personal view: the epics, macros and tasks of every project as a
 * tree (project → epic → macro → task), one line per item with its name and deadline.
 */
export function PersonalTree({
  state,
  selectedKey,
  onSelect,
  onEdit,
}: {
  state: PersonalTreeState;
  selectedKey: string | null;
  onSelect: (item: TodoNode) => void;
  onEdit: (item: TodoNode) => void;
}) {
  const t = useTranslation("personalTree");
  return (
    <div className="personal-tree">
      <div className="personal-tree__toolbar">
        <h2 className="personal-tree__title">{t("title")}</h2>
      </div>
      {state.kind === "loading" && <p className="personal-tree__message">{t("loading")}</p>}
      {state.kind === "error" && (
        <p className="personal-tree__message personal-tree__message--error">
          {t("loadError")} {state.message}
        </p>
      )}
      {state.kind === "ready" &&
        (state.projects.length === 0 ? (
          <p className="personal-tree__message">{t("empty")}</p>
        ) : (
          <ul className="personal-tree__list personal-tree__list--root" aria-label={t("label")}>
            {state.projects.map((project) => (
              <PersonalTreeProject
                key={project.projectId}
                project={project}
                selectedKey={selectedKey}
                onSelect={onSelect}
                onEdit={onEdit}
              />
            ))}
          </ul>
        ))}
    </div>
  );
}
