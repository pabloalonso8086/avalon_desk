import { useEffect, useState } from "react";
import { currentBranch } from "~/lib/api/git";

/** How often the branch is read again, so a checkout made in the terminal shows up. */
const REFRESH_MS = 3000;

/** State of the branch checked out in a folder. */
export type CurrentBranchState =
  | { kind: "loading" }
  | { kind: "branch"; name: string }
  | { kind: "detached" }
  /** Not a git repo, or git failed. */
  | { kind: "none" };

/**
 * Branch checked out in `cwd`. Read on mount, every few seconds and when the window gets
 * the focus back (e.g. after a checkout made outside the app).
 */
export function useCurrentBranch(cwd: string): CurrentBranchState {
  const [state, setState] = useState<CurrentBranchState>({ kind: "loading" });

  useEffect(() => {
    let alive = true;
    let running = false;

    async function refresh() {
      if (running) return;
      running = true;
      try {
        const name = await currentBranch(cwd);
        if (!alive) return;
        setState((previous) => {
          const next: CurrentBranchState = name === null ? { kind: "detached" } : { kind: "branch", name };
          return same(previous, next) ? previous : next;
        });
      } catch {
        if (alive) setState((previous) => (previous.kind === "none" ? previous : { kind: "none" }));
      } finally {
        running = false;
      }
    }

    void refresh();
    const timer = window.setInterval(() => void refresh(), REFRESH_MS);
    window.addEventListener("focus", refresh);
    return () => {
      alive = false;
      window.clearInterval(timer);
      window.removeEventListener("focus", refresh);
    };
  }, [cwd]);

  return state;
}

function same(a: CurrentBranchState, b: CurrentBranchState): boolean {
  if (a.kind !== b.kind) return false;
  return a.kind !== "branch" || b.kind !== "branch" || a.name === b.name;
}
