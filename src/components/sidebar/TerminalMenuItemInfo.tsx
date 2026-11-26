import { useTranslation } from "~/i18n";
import type { AgentState } from "~/lib/api/terminal";
import { ClaudeStateIcon } from "./ClaudeStateIcon";
import { useCurrentBranch } from "./useCurrentBranch";

/**
 * Second line of a sidebar terminal: the state of Claude Code, if it is running in the
 * terminal, followed by the branch checked out in its folder (user data), or a notice
 * when HEAD is detached. No branch text while loading or outside a git repo.
 * Left-aligned; a branch that does not fit is cut with "...".
 */
export function TerminalMenuItemInfo({ cwd, agent }: { cwd: string; agent?: Exclude<AgentState, "ended"> }) {
  const t = useTranslation("terminalMenuItemInfo");
  const branch = useCurrentBranch(cwd);

  let text = "";
  if (branch.kind === "branch") text = branch.name;
  else if (branch.kind === "detached") text = t("detached");

  return (
    <div className="terminal-menu-item__info">
      {agent && <ClaudeStateIcon state={agent} />}
      <div className="terminal-menu-item__branch" title={text || undefined}>
        {text}
      </div>
    </div>
  );
}
