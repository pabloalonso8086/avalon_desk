import { useTranslation } from "~/i18n";
import { GitlabIcon } from "./GitlabIcon";

/**
 * GitLab icon of a sidebar project that has GitLab repositories. There is no
 * synchronization with GitLab yet: it only marks the project, in muted color, and the
 * tooltip says so.
 */
export function GitlabStatusIcon() {
  const t = useTranslation("gitlabStatusIcon");
  return (
    <span className="gitlab-status-icon" title={t("notAvailable")} role="img" aria-label={t("notAvailable")}>
      <GitlabIcon />
    </span>
  );
}
