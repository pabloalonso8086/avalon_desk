import { useMatchRoute, useNavigate } from "@tanstack/react-router";
import type { TerminalSession } from "~/components/terminals/TerminalsProvider";
import { useTerminals } from "~/components/terminals/TerminalsProvider";
import { MenuItem } from "./MenuItem";
import { TerminalMenuItemInfo } from "./TerminalMenuItemInfo";

/**
 * One running terminal in the sidebar, in two lines: the repo name followed by the macro
 * that holds the lock of the repo, if it was opened from one (both user data), and the
 * state of Claude Code (if running) with the branch checked out in its folder. Clicking it
 * opens its project and shows it in the bottom panel of the minion. It is marked while
 * it is the terminal on screen.
 */
export function TerminalMenuItem({ session }: { session: TerminalSession }) {
  const navigate = useNavigate();
  const matchRoute = useMatchRoute();
  const { shown, show, agents } = useTerminals();
  const projectId = String(session.projectId);
  const projectActive = Boolean(matchRoute({ to: "/projects/$projectId", params: { projectId } }));
  const active = projectActive && shown[session.projectId] === session.repoId;

  function open() {
    show(session.projectId, session.repoId);
    void navigate({ to: "/projects/$projectId", params: { projectId } });
  }

  return (
    <li title={session.cwd}>
      <MenuItem label={session.macroName === null ? session.name : `${session.name} · ${session.macroName}`} active={active} onClick={open}>
        <TerminalMenuItemInfo cwd={session.cwd} agent={agents[session.repoId]} />
      </MenuItem>
    </li>
  );
}
