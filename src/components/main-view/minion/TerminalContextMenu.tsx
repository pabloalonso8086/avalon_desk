import { ContextMenu } from "~/components/context-menu/ContextMenu";
import type { ContextMenuPoint } from "~/components/context-menu/ContextMenu";
import { ContextMenuSeparator } from "~/components/context-menu/ContextMenuSeparator";
import { useTerminals } from "~/components/terminals/TerminalsProvider";
import { useTranslation } from "~/i18n";
import { claudeLaunchCommand } from "~/lib/api/terminal";
import { claudeCommands } from "~/lib/claude";
import type { ClaudeCommand } from "~/lib/claude";
import { TerminalClaudeItem } from "./TerminalClaudeItem";
import { TerminalCommandItem } from "./TerminalCommandItem";
import { TerminalCopyItem } from "./TerminalCopyItem";
import { TerminalPasteItem } from "./TerminalPasteItem";

/**
 * Context menu of a terminal, in three sections separated by a line:
 * 1. *claude*: starts Claude Code with the project workspace (the other repos, read only).
 *    Only while Claude is not running in the terminal.
 * 2. Claude Code slash commands (`claudeCommands`). Only with Claude waiting for orders
 *    (`idle` or `done`).
 * 3. Copy (the selection, taken when the menu opened) and paste.
 * If the launch line cannot be prepared, `notice` shows why in the terminal.
 */
export function TerminalContextMenu({
  at,
  projectId,
  repoId,
  selection,
  paste,
  notice,
  onClose,
}: {
  at: ContextMenuPoint;
  projectId: number;
  repoId: number;
  selection: string;
  paste: (text: string) => void;
  notice: (message: string) => void;
  onClose: () => void;
}) {
  const t = useTranslation("terminalContextMenu");
  const { agents, send } = useTerminals();
  const agent = agents[repoId];
  const claudeRunning = agent !== undefined;
  const claudeReady = agent === "idle" || agent === "done";

  async function launch() {
    try {
      await send(repoId, await claudeLaunchCommand(projectId, repoId));
    } catch (error) {
      notice(launchError(String(error)));
    }
  }

  function launchError(code: string): string {
    if (code === "claude_repo_not_in_project") return t("errorNotInProject");
    if (code === "claude_repo_no_path") return t("errorNoPath");
    console.error("Could not prepare the Claude launch", code);
    return t("errorLaunch");
  }

  function command({ line, working }: ClaudeCommand) {
    send(repoId, line, { working }).catch((error: unknown) => console.error("Could not send the command", error));
  }

  return (
    <ContextMenu at={at} label={t("label")} onClose={onClose}>
      <TerminalClaudeItem disabled={claudeRunning} onSelect={() => void launch()} onClose={onClose} />
      <ContextMenuSeparator />
      {claudeCommands.map((item) => (
        <TerminalCommandItem
          key={item.line}
          command={item.line}
          disabled={!claudeReady}
          onSelect={() => command(item)}
          onClose={onClose}
        />
      ))}
      <ContextMenuSeparator />
      <TerminalCopyItem selection={selection} onClose={onClose} />
      <TerminalPasteItem paste={paste} onClose={onClose} />
    </ContextMenu>
  );
}
