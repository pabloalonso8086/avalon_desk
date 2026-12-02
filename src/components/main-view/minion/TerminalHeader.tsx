import type { TerminalSession } from "~/components/terminals/TerminalsProvider";
import { TerminalHeaderBranch } from "./TerminalHeaderBranch";
import { TerminalHeaderIcon } from "./TerminalHeaderIcon";
import { TerminalHeaderRepo } from "./TerminalHeaderRepo";

/**
 * Top bar of the terminal panel, as wide as the view: terminal icon, repository of the
 * shown terminal (GitHub icon + name) and the branch checked out in its folder.
 */
export function TerminalHeader({ session }: { session: TerminalSession }) {
  return (
    <div className="terminal-header">
      <TerminalHeaderIcon />
      <TerminalHeaderRepo name={session.name} />
      <TerminalHeaderBranch cwd={session.cwd} />
    </div>
  );
}
