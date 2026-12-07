import IconTerminal from "~icons/codicon/terminal";
import { useTranslation } from "~/i18n";

/** Whether a terminal can be opened in a repo: yes, it already has one, or it has no folder. */
export type RepoTerminalStatus = "ready" | "open" | "noPath";

/**
 * Codicon `terminal` (the one of the terminal panel) at the start of a repo option of the
 * project context menu, colored by `status`: green if a terminal can be opened, gray if
 * the repo already has one, red if it has no local folder.
 */
export function ProjectRepoTerminalIcon({ status }: { status: RepoTerminalStatus }) {
  const t = useTranslation("projectRepoTerminalIcon");
  return (
    <IconTerminal
      className={`context-menu-item__icon project-repo-terminal-icon--${status}`}
      role="img"
      aria-label={t(status)}
    />
  );
}
