import { createContext, useCallback, useContext, useMemo, useState } from "react";
import type { ReactNode } from "react";
import type { AgentState } from "~/lib/api/terminal";

/**
 * One running terminal. There is at most one per repository (`repoId`), opened from a
 * macro that locks the repository until the shell ends (spec/data-model.md, "Bloqueo de
 * repositorio").
 */
export type TerminalSession = {
  /** Repository the terminal belongs to. */
  repoId: number;
  /** Macro that opened the terminal and holds the lock of its repository. */
  macroId: number;
  /** Name of that macro (user data), shown next to the terminal name. */
  macroName: string;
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
};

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

  const value = useMemo(
    () => ({ terminals, shown, error, agents, open, show, remove, setAgent, userInput }),
    [terminals, shown, error, agents, open, show, remove, setAgent, userInput],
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
