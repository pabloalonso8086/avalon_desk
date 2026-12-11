import IconTerminal from "~icons/codicon/terminal";
import { useTranslation } from "~/i18n";

/**
 * Whether a terminal can be opened in a repo: yes, it already has one, it has no local
 * folder, or there is no repo at all (a macro without repo).
 */
export type RepoTerminalStatus = "ready" | "open" | "noPath" | "noRepo";

/**
 * Codicon `terminal` (the one of the terminal panel) at the start of a context menu option
 * that opens a terminal, or of a repo in the sidebar, colored by `status`: green if a
 * terminal can be opened, gray if the repo already has one, red if it has no local folder
 * or there is no repo. `className` sets its size and place (a context menu icon by default).
 */
export function RepoTerminalIcon({
  status,
  className = "context-menu-item__icon",
}: {
  status: RepoTerminalStatus;
  className?: string;
}) {
  const t = useTranslation("repoTerminalIcon");
  return (
    <IconTerminal
      className={`${className} repo-terminal-icon--${status}`}
      role="img"
      aria-label={t(status)}
    />
  );
}
