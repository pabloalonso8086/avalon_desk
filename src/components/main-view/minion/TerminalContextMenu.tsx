import { ContextMenu } from "~/components/context-menu/ContextMenu";
import type { ContextMenuPoint } from "~/components/context-menu/ContextMenu";
import { ContextMenuSeparator } from "~/components/context-menu/ContextMenuSeparator";
import { useEffect, useState } from "react";
import { useTerminals } from "~/components/terminals/TerminalsProvider";
import { useTranslation } from "~/i18n";
import { AGENT_COMMAND_TYPE, CONSOLE_COMMAND_TYPE, listCommands } from "~/lib/api/commands";
import type { Command } from "~/lib/api/commands";
import { claudeLaunchCommand } from "~/lib/api/terminal";
import { TerminalClaudeItem } from "./TerminalClaudeItem";
import { TerminalCommandItem } from "./TerminalCommandItem";
import { TerminalCopyItem } from "./TerminalCopyItem";
import { TerminalPasteItem } from "./TerminalPasteItem";

/**
 * Context menu of a terminal, in three sections separated by a line:
 * 1. *claude*: starts Claude Code with the project workspace (the other repos, read only).
 *    Only while Claude is not running in the terminal.
 * 2. Saved commands (Settings > Commands), loaded when the menu opens: without Claude
 *    running, those of type "consola"; with Claude running, those of type "agente", only
 *    enabled with Claude waiting for orders (`idle` or `done`). Without commands of that
 *    type, the section and its separator are not shown. A command marked
 *    `immediately_send` is sent (Enter pressed); otherwise it is only typed, waiting for
 *    the user.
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
  const [saved, setSaved] = useState<Command[]>([]);

  useEffect(() => {
    let cancelled = false;
    listCommands()
      .then((list) => {
        if (!cancelled) setSaved(list);
      })
      .catch((error: unknown) => console.error("Could not load the commands", error));
    return () => {
      cancelled = true;
    };
  }, []);

  const commandType = claudeRunning ? AGENT_COMMAND_TYPE : CONSOLE_COMMAND_TYPE;
  const commands = saved.filter((item) => item.command_type === commandType);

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

  // Not taken as working: built-in slash commands (`/usage`…) fire no hook that would end
  // that state, while a real prompt fires `UserPromptSubmit`, which marks it as working.
  function command(item: Command) {
    send(repoId, item.command, { working: false, submit: item.immediately_send }).catch((error: unknown) => console.error("Could not send the command", error));
  }

  return (
    <ContextMenu at={at} label={t("label")} onClose={onClose}>
      <TerminalClaudeItem disabled={claudeRunning} onSelect={() => void launch()} onClose={onClose} />
      {commands.length > 0 && <ContextMenuSeparator />}
      {commands.map((item) => (
        <TerminalCommandItem
          key={item.id}
          command={item.command}
          disabled={claudeRunning && !claudeReady}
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
