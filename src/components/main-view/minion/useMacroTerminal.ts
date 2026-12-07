import { useCallback } from "react";
import { useTerminals } from "~/components/terminals/TerminalsProvider";

/**
 * Why a command cannot be sent to Claude Code now: the repo has no terminal, another macro
 * holds it, Claude Code is not running in it, or it is busy (working or waiting for an
 * answer). `null`: it can.
 */
export type MacroTerminalBlock = "noRepo" | "noTerminal" | "otherMacro" | "noClaude" | "busy";

/**
 * Terminal of the repo of a macro, to send commands to Claude Code: only while Claude waits
 * for orders (`idle` or `done`) and, unless `anyMacro`, only the one this macro opened (or
 * one opened from the project, with no macro).
 * `send` types the line, presses Enter and shows the terminal in the project.
 */
export function useMacroTerminal(projectId: number, macroId: number, repoId: number | null, anyMacro = false) {
  const { terminals, agents, send, show } = useTerminals();
  const session = repoId === null ? undefined : terminals.find((open) => open.repoId === repoId);
  const agent = repoId === null ? undefined : agents[repoId];

  let block: MacroTerminalBlock | null = null;
  if (repoId === null) block = "noRepo";
  else if (!session) block = "noTerminal";
  else if (!anyMacro && session.macroId !== null && session.macroId !== macroId) block = "otherMacro";
  else if (!agent) block = "noClaude";
  else if (agent !== "idle" && agent !== "done") block = "busy";

  const sendLine = useCallback(
    async (line: string) => {
      if (repoId === null) return;
      show(projectId, repoId);
      await send(repoId, line, { macroId });
    },
    [projectId, macroId, repoId, send, show],
  );

  return { block, send: sendLine };
}
