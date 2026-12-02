import { createContext, useCallback, useContext, useEffect, useMemo, useState } from "react";
import type { ReactNode } from "react";
import {
  GITHUB_SYNC_FINISHED,
  GITHUB_SYNC_STARTED,
  getGithubSyncState,
  onGithubSync,
  syncGithub,
} from "~/lib/api/github";
import { notifyItemsChanged } from "~/lib/events";

type GithubSyncContextValue = {
  /** Projects being synchronized right now. */
  syncing: ReadonlySet<number>;
  /** Error of the last synchronization of each project (absent if it went well). */
  errors: ReadonlyMap<number, string>;
  /**
   * Projects whose last synchronization went well. A project in neither `synced` nor
   * `errors` has not been synchronized since the app started.
   */
  synced: ReadonlySet<number>;
  /** Synchronizes a project now. */
  sync: (projectId: number, updateLocal?: boolean) => void;
};

const GithubSyncContext = createContext<GithubSyncContextValue | null>(null);

/**
 * State of the GitHub synchronization, for every project. The backend synchronizes at
 * startup, periodically and after adding a repo; its events keep this state up to date,
 * and the items of the open views reload when it finishes. On mount it asks the backend
 * for the result of the syncs that ended before the events were listened to.
 */
export function GithubSyncProvider({ children }: { children: ReactNode }) {
  const [syncing, setSyncing] = useState<ReadonlySet<number>>(new Set());
  const [errors, setErrors] = useState<ReadonlyMap<number, string>>(new Map());
  const [synced, setSynced] = useState<ReadonlySet<number>>(new Set());

  useEffect(() => {
    // Once an event arrives, it is newer than the state asked on mount.
    let received = false;
    const unlisteners = [
      onGithubSync(GITHUB_SYNC_STARTED, ({ project_ids }) => {
        received = true;
        setSyncing((current) => new Set([...current, ...project_ids]));
      }),
      onGithubSync(GITHUB_SYNC_FINISHED, ({ project_ids, errors: failed }) => {
        received = true;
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
        setSynced((current) => {
          const next = new Set([...current].filter((id) => !project_ids.includes(id)));
          for (const id of project_ids) {
            if (!failed.some((error) => error.project_id === id)) next.add(id);
          }
          return next;
        });
        notifyItemsChanged();
      }),
    ];
    getGithubSyncState()
      .then((state) => {
        if (received) return;
        setSyncing(new Set(state.syncing));
        const failed = new Map<number, string>();
        for (const result of state.results) if (result.error) failed.set(result.project_id, result.error);
        setErrors(failed);
        setSynced(new Set(state.results.filter((result) => !result.error).map((result) => result.project_id)));
        // The views may have loaded their items before that sync ended.
        if (state.results.length > 0) notifyItemsChanged();
      })
      .catch((error: unknown) => console.error("Could not read the GitHub sync state", error));
    return () => {
      for (const unlisten of unlisteners) void unlisten.then((stop) => stop());
    };
  }, []);

  const sync = useCallback((projectId: number, updateLocal = false) => {
    // Errors also arrive through the finished event, which updates the state.
    syncGithub(projectId, updateLocal).catch((error: unknown) => console.error("GitHub sync failed", error));
  }, []);

  const value = useMemo(() => ({ syncing, errors, synced, sync }), [syncing, errors, synced, sync]);
  return <GithubSyncContext.Provider value={value}>{children}</GithubSyncContext.Provider>;
}

export function useGithubSync(): GithubSyncContextValue {
  const context = useContext(GithubSyncContext);
  if (!context) throw new Error("useGithubSync must be used inside <GithubSyncProvider>");
  return context;
}
