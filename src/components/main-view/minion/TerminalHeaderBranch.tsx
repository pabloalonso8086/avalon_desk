import IconBranch from "~icons/codicon/git-branch";
import { useCurrentBranch } from "~/components/sidebar/useCurrentBranch";
import { useTranslation } from "~/i18n";

/**
 * Branch checked out in the folder of the shown terminal (user data), with the codicon
 * `git-branch`; a notice when HEAD is detached. Nothing while loading or outside a git
 * repo. It is read again every few seconds, so a checkout made in the terminal shows up.
 */
export function TerminalHeaderBranch({ cwd }: { cwd: string }) {
  const t = useTranslation("terminalHeaderBranch");
  const branch = useCurrentBranch(cwd);

  let text = "";
  if (branch.kind === "branch") text = branch.name;
  else if (branch.kind === "detached") text = t("detached");
  if (!text) return null;

  return (
    <span className="terminal-header__item terminal-header__item--branch" title={`${t("label")}: ${text}`}>
      <IconBranch className="terminal-header__icon" aria-hidden="true" />
      <span className="terminal-header__text">{text}</span>
    </span>
  );
}
