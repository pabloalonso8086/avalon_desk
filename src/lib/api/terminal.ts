import { Channel, invoke } from "@tauri-apps/api/core";

/**
 * State of Claude Code in a terminal, reported by its hooks: session open without a
 * request (`idle`), working, waiting for the user (a permission or a question), request
 * finished (`done`) or exited (`ended`).
 */
export type AgentState = "idle" | "working" | "waiting" | "done" | "ended";

/** What the shell of a session sends: text to show, its end, or the state of Claude Code. */
export type TerminalEvent =
  | { kind: "output"; data: string }
  | { kind: "exit" }
  | { kind: "agent"; state: AgentState };

/**
 * Opens PowerShell in `cwd` with the given size (characters). `onEvent` receives its
 * output and its end. Returns the session id. Fails with `terminal_no_folder`.
 */
export async function openTerminal(
  cwd: string,
  cols: number,
  rows: number,
  onEvent: (event: TerminalEvent) => void,
): Promise<number> {
  const channel = new Channel<TerminalEvent>();
  channel.onmessage = onEvent;
  return invoke<number>("terminal_open", { cwd, cols, rows, onEvent: channel });
}

/** Sends typed text to the shell. */
export async function writeTerminal(id: number, data: string): Promise<void> {
  await invoke("terminal_write", { id, data });
}

/** Adapts the shell to the visible size, in characters. */
export async function resizeTerminal(id: number, cols: number, rows: number): Promise<void> {
  await invoke("terminal_resize", { id, cols, rows });
}

/** Ends the shell and forgets the session. */
export async function closeTerminal(id: number): Promise<void> {
  await invoke("terminal_close", { id });
}

/**
 * Links a terminal to the macro that sends it a command: the branches and issues Claude
 * Code creates there are linked to that macro (merging it into another macro that already
 * has them).
 */
export async function linkTerminal(id: number, macroId: number): Promise<void> {
  await invoke("terminal_link", { id, macroId });
}

/**
 * Writes the workspace files of the terminal of `repoId` in `projectId` and returns the
 * command line that launches Claude Code with them: the other repos of the project to
 * consult (read only) and the map of the workspace. Fails with `claude_repo_not_in_project`
 * or `claude_repo_no_path`.
 */
export async function claudeLaunchCommand(projectId: number, repoId: number): Promise<string> {
  return invoke<string>("claude_launch_command", { projectId, repoId });
}
