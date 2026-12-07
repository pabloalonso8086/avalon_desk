/**
 * Claude Code slash commands offered in the context menu of a terminal. They are typed
 * as they are, so they are not translated.
 *
 * `working`: whether Claude is taken as working after sending it. These are built-in
 * commands that do not fire the `UserPromptSubmit` and `Stop` hooks (`claude_hooks.rs`),
 * so nothing would end a "working" state. Only `/compact` works for a while, and it ends
 * with a `SessionStart` hook (source `compact`), which brings the state back to `idle`.
 */
export const claudeCommands = [
  { line: "/usage", working: false },
  { line: "/context", working: false },
  { line: "/compact", working: true },
  { line: "/status", working: false },
] as const;

export type ClaudeCommand = (typeof claudeCommands)[number];
