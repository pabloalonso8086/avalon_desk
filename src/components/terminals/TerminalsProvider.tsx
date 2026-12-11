import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState } from "react";
import type { ReactNode } from "react";
import { onItemsChanged, onMacroLinked, onMacrosMerged } from "~/lib/api/items";
import type { AgentState } from "~/lib/api/terminal";
import { linkTerminal, writeTerminal } from "~/lib/api/terminal";
import { notifyItemsChanged } from "~/lib/events";

/**
 * Wait between the text sent to a terminal and its Enter, so Claude Code does not take
 * the Enter as part of a paste.
 */
const SUBMIT_DELAY_MS = 150;

/**
 * One running terminal. There is at most one per repository (`repoId`), which it locks
 * until the shell ends (spec/data-model.md, "Bloqueo de repositorio"). It is opened from a
 * macro, which then holds the lock, or from the context menu of a project, with no macro.
 */
export type TerminalSession = {
  /** Repository the terminal belongs to. */
  repoId: number;
  /** Macro that opened the terminal and holds the lock of its repository. `null`: opened from the project. */
  macroId: number | null;
  /** Name of that macro (user data), shown next to the terminal name. `null` without macro. */
  macroName: string | null;
  /** Local folder of the repository, where the shell runs. */
  cwd: string;
  /** Shown in the sidebar: the last part of the repo URL, without `.git`. */
  name: string;
  /** Project whose view holds the terminal (in the bottom panel of its minion). */
  projectId: number;
};

type TerminalsContextValue = {
  /** Running terminals, in opening order. */
  terminals: TerminalSession[];
  /** Terminal shown in the minion of each project, by repository. */
  shown: Record<number, number | undefined>;
  /** The last terminal could not be opened. */
  error: boolean;
  /** State of Claude Code in each terminal, by repository. Missing: Claude is not running. */
  agents: Record<number, Exclude<AgentState, "ended"> | undefined>;
  /** Opens a terminal for a repository that has none (not locked), and shows it in its project. */
  open: (session: TerminalSession) => void;
  /** Shows the open terminal of a repository in the minion of its project. */
  show: (projectId: number, repoId: number) => void;
  /** Forgets a terminal whose shell has ended (`failed`: it could not be opened). */
  remove: (repoId: number, failed?: boolean) => void;
  /** Records a state of Claude Code reported by the terminal of a repository. */
  setAgent: (repoId: number, state: AgentState) => void;
  /**
   * The user typed in the terminal of a repository. If Claude was waiting for them, it
   * is working again: answering a permission does not fire any hook.
   */
  userInput: (repoId: number) => void;
  /**
   * The shell of the terminal of a repository is open, with this backend session id. It
   * is linked to the macro that opened it, if any.
   */
  opened: (repoId: number, sessionId: number, macroId: number | null) => void;
  /**
   * Types a line in the terminal of a repository and presses Enter (e.g. a Faro command
   * for Claude Code). False if its shell is not open.
   * With `macroId`, the terminal is linked to that macro first: the branch and issue that
   * Claude creates are linked to it (spec/data-model.md, "Vincular rama e issue").
   * With `working` (default true), a running Claude is then taken as working; false for
   * lines that fire no hook to end that state (built-in slash commands, `~/lib/claude`).
   * With `submit` false (default true), the line is only typed, without pressing Enter,
   * for the user to finish it; Claude's state is then left as it is.
   */
  send: (repoId: number, line: string, options?: SendOptions) => Promise<boolean>;
};

type SendOptions = { macroId?: number; working?: boolean; submit?: boolean };

const TerminalsContext = createContext<TerminalsContextValue | null>(null);

/**
 * Terminals of the whole app. The sidebar lists them and opens new ones (one per
 * repository, owned by the macro that opened it); each project view shows its own in the bottom panel of the minion.
 * They live until their shell ends.
 */
export function TerminalsProvider({ children }: { children: ReactNode }) {
  const [terminals, setTerminals] = useState<TerminalSession[]>([]);
  const [shown, setShown] = useState<Record<number, number | undefined>>({});
  const [error, setError] = useState(false);
  const [agents, setAgents] = useState<TerminalsContextValue["agents"]>({});
  // Backend session of each open shell, by repository (only used to write to it).
  const sessions = useRef(new Map<number, number>());

  const show = useCallback((projectId: number, repoId: number) => {
    setShown((current) => (current[projectId] === repoId ? current : { ...current, [projectId]: repoId }));
  }, []);

  const open = useCallback(
    (session: TerminalSession) => {
      if (terminals.some((running) => running.repoId === session.repoId)) return;
      setError(false);
      setTerminals((list) => [...list, session]);
      show(session.projectId, session.repoId);
    },
    [terminals, show],
  );

  const remove = useCallback((repoId: number, failed = false) => {
    sessions.current.delete(repoId);
    setTerminals((list) => list.filter((open) => open.repoId !== repoId));
    setShown((current) => {
      const next = { ...current };
      for (const key of Object.keys(next)) {
        if (next[Number(key)] === repoId) delete next[Number(key)];
      }
      return next;
    });
    setAgents((current) => withoutKey(current, repoId));
    if (failed) setError(true);
  }, []);

  const setAgent = useCallback((repoId: number, state: AgentState) => {
    setAgents((current) => {
      if (state === "ended") return withoutKey(current, repoId);
      return current[repoId] === state ? current : { ...current, [repoId]: state };
    });
  }, []);

  const userInput = useCallback((repoId: number) => {
    setAgents((current) => (current[repoId] === "waiting" ? { ...current, [repoId]: "working" } : current));
  }, []);

  const opened = useCallback((repoId: number, sessionId: number, macroId: number | null) => {
    sessions.current.set(repoId, sessionId);
    if (macroId === null) return;
    linkTerminal(sessionId, macroId).catch((reason: unknown) => console.error("Could not link the terminal", reason));
  }, []);

  const send = useCallback(async (repoId: number, line: string, { macroId, working = true, submit = true }: SendOptions = {}) => {
    const sessionId = sessions.current.get(repoId);
    if (sessionId === undefined) return false;
    if (macroId !== undefined) {
      await linkTerminal(sessionId, macroId).catch((reason: unknown) =>
        console.error("Could not link the terminal", reason),
      );
    }
    await writeTerminal(sessionId, line);
    if (!submit) return true;
    await new Promise((resolve) => window.setTimeout(resolve, SUBMIT_DELAY_MS));
    await writeTerminal(sessionId, "\r");
    if (working) setAgents((current) => (repoId in current ? { ...current, [repoId]: "working" } : current));
    return true;
  }, []);

  // A macro merged into another one (`macros-merged`): its terminals now belong to the
  // other macro, and the views reload their items. Same reload when a terminal linked a
  // branch or an issue to its macro, or when Claude planned items with the Avalon MCP.
  useEffect(() => {
    const unlisteners = [
      onMacrosMerged(({ from, into }) => {
        setTerminals((list) =>
          list.some((open) => open.macroId === from)
            ? list.map((open) => (open.macroId === from ? { ...open, macroId: into } : open))
            : list,
        );
        notifyItemsChanged();
      }),
      onMacroLinked(notifyItemsChanged),
      onItemsChanged(notifyItemsChanged),
    ];
    return () => {
      for (const unlisten of unlisteners) void unlisten.then((stop) => stop());
    };
  }, []);

  const value = useMemo(
    () => ({ terminals, shown, error, agents, open, show, remove, setAgent, userInput, opened, send }),
    [terminals, shown, error, agents, open, show, remove, setAgent, userInput, opened, send],
  );
  return <TerminalsContext.Provider value={value}>{children}</TerminalsContext.Provider>;
}

/** `record` without `key` (the same object if it was not there). */
function withoutKey<T>(record: Record<number, T>, key: number): Record<number, T> {
  if (!(key in record)) return record;
  const next = { ...record };
  delete next[key];
  return next;
}

export function useTerminals(): TerminalsContextValue {
  const context = useContext(TerminalsContext);
  if (!context) throw new Error("useTerminals must be used inside <TerminalsProvider>");
  return context;
}
