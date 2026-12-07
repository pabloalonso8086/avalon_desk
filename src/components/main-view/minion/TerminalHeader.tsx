import type { TerminalSession } from "~/components/terminals/TerminalsProvider";
import { TerminalHeaderBranch } from "./TerminalHeaderBranch";
import { TerminalHeaderClose } from "./TerminalHeaderClose";
import { TerminalHeaderIcon } from "./TerminalHeaderIcon";
import { TerminalHeaderMaximize } from "./TerminalHeaderMaximize";
import { TerminalHeaderRepo } from "./TerminalHeaderRepo";

/**
 * Top bar of the terminal panel, as wide as the view: terminal icon, repository of the
 * shown terminal (GitHub icon + name) and the branch checked out in its folder; at the
 * right end, maximize (`TerminalHeaderMaximize`) and close (`TerminalHeaderClose`).
 */
export function TerminalHeader({
  session,
  maximized,
  onToggleMaximize,
  onClose,
}: {
  session: TerminalSession;
  maximized: boolean;
  onToggleMaximize: () => void;
  onClose: () => void;
}) {
  return (
    <div className="terminal-header">
      <TerminalHeaderIcon />
      <TerminalHeaderRepo name={session.name} />
      <TerminalHeaderBranch cwd={session.cwd} />
      <div className="terminal-header__actions">
        <TerminalHeaderMaximize maximized={maximized} onToggle={onToggleMaximize} />
        <TerminalHeaderClose name={session.name} onClose={onClose} />
      </div>
    </div>
  );
}
