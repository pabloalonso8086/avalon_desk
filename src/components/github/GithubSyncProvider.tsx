import { createContext, useCallback, useContext, useEffect, useMemo, useState } from "react";
import type { ReactNode } from "react";
import { GITHUB_SYNC_FINISHED, GITHUB_SYNC_STARTED, onGithubSync, syncGithub } from "~/lib/api/github";
import { notifyItemsChanged } from "~/lib/events";

type GithubSyncContextValue = {
  /** Projects being synchronized right now. */
  syncing: ReadonlySet<number>;
  /** Error of the last synchronization of each project (absent if it went well). */
  errors: ReadonlyMap<number, string>;
  /** Synchronizes a project now. */
  sync: (projectId: number) => void;
};

const GithubSyncContext = createContext<GithubSyncContextValue | null>(null);

/**
 * State of the GitHub synchronization, for every project. The backend synchronizes at
 * startup and periodically on its own; its events keep this state up to date, and the
 * items of the open views reload when it finishes.
 */
export function GithubSyncProvider({ children }: { children: ReactNode }) {
  const [syncing, setSyncing] = useState<ReadonlySet<number>>(new Set());
  const [errors, setErrors] = useState<ReadonlyMap<number, string>>(new Map());

  useEffect(() => {
    const unlisteners = [
      onGithubSync(GITHUB_SYNC_STARTED, ({ project_ids }) => {
        setSyncing((current) => new Set([...current, ...project_ids]));
      }),
      onGithubSync(GITHUB_SYNC_FINISHED, ({ project_ids, errors: failed }) => {
        setSyncing((current) => new Set([...current].filter((id) => !project_ids.includes(id))));
        setErrors((current) => {
          const next = new Map(current);
          for (const id of project_ids) next.delete(id);
          for (const error of failed) {
            const previous = next.get(error.project_id);
            next.set(error.project_id, previous ? `${previous}\n${error.message}` : error.message);
          }
          return next;
        });
        notifyItemsChanged();
      }),
    ];
    return () => {
      for (const unlisten of unlisteners) void unlisten.then((stop) => stop());
    };
  }, []);

  const sync = useCallback((projectId: number) => {
    // Errors also arrive through the finished event, which updates the state.
    syncGithub(projectId).catch((error: unknown) => console.error("GitHub sync failed", error));
  }, []);

  const value = useMemo(() => ({ syncing, errors, sync }), [syncing, errors, sync]);
  return <GithubSyncContext.Provider value={value}>{children}</GithubSyncContext.Provider>;
}

export function useGithubSync(): GithubSyncContextValue {
  const context = useContext(GithubSyncContext);
  if (!context) throw new Error("useGithubSync must be used inside <GithubSyncProvider>");
  return context;
}
