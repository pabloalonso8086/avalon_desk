import { HomeMenuItem } from "~/components/sidebar/HomeMenuItem";
import { ProjectMenu } from "~/components/sidebar/ProjectMenu";
import { SettingsMenuItem } from "~/components/sidebar/SettingsMenuItem";
import { TerminalMenu } from "~/components/sidebar/TerminalMenu";

/**
 * Left column: Home, scrollable project list, running terminals and Settings at the
 * bottom. Width in px. The native context menu is never shown here: entries open their
 * own (`ContextMenu`), the rest none.
 */
export function Sidebar({ width }: { width: number }) {
  return (
    <nav className="sidebar" style={{ width }} onContextMenu={(event) => event.preventDefault()}>
      <HomeMenuItem />
      <ProjectMenu />
      <TerminalMenu />
      <div className="sidebar__footer">
        <SettingsMenuItem />
      </div>
    </nav>
  );
}
