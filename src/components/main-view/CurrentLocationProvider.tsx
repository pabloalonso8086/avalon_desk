import { createContext, useCallback, useContext, useState } from "react";
import type { ReactNode } from "react";
import type { ItemType } from "~/lib/api/items";

/** One item of the current location, below the project. */
export type LocationSegment = { key: string; type: ItemType; name: string };

/** What the active project view is showing: the project and the selected item with its upper items. */
export type CurrentLocation = {
  projectId: number;
  projectName: string;
  segments: LocationSegment[];
  /** Selected item (null: the project itself), with its repo, e.g. to open a terminal. */
  item: { type: ItemType; id: number; name: string; repoId: number | null; repoPath: string | null } | null;
  /** Selects an item by key, or the project itself with null. */
  select: (key: string | null) => void;
};

const LocationContext = createContext<CurrentLocation | null>(null);
const PublishContext = createContext<((location: CurrentLocation | null) => void) | null>(null);

/**
 * Request to select a project itself (no ToDo item), e.g. from the sidebar. `seq` changes
 * on every request, so repeating it for the same project is noticed.
 */
export type ProjectSelectionRequest = { projectId: number; seq: number };

const SelectionRequestContext = createContext<ProjectSelectionRequest | null>(null);
const RequestSelectionContext = createContext<((projectId: number) => void) | null>(null);

/**
 * Shares the location of the active project view with the title bar, and lets the
 * sidebar ask a project view to select the project itself.
 * Setters and values go in separate contexts, so who only writes does not re-render.
 */
export function CurrentLocationProvider({ children }: { children: ReactNode }) {
  const [location, setLocation] = useState<CurrentLocation | null>(null);
  const [request, setRequest] = useState<ProjectSelectionRequest | null>(null);
  const requestSelection = useCallback(
    (projectId: number) => setRequest((previous) => ({ projectId, seq: (previous?.seq ?? 0) + 1 })),
    [],
  );
  return (
    <PublishContext.Provider value={setLocation}>
      <RequestSelectionContext.Provider value={requestSelection}>
        <SelectionRequestContext.Provider value={request}>
          <LocationContext.Provider value={location}>{children}</LocationContext.Provider>
        </SelectionRequestContext.Provider>
      </RequestSelectionContext.Provider>
    </PublishContext.Provider>
  );
}

export function useCurrentLocation(): CurrentLocation | null {
  return useContext(LocationContext);
}

export function usePublishLocation(): (location: CurrentLocation | null) => void {
  const publish = useContext(PublishContext);
  if (!publish) throw new Error("usePublishLocation must be used inside <CurrentLocationProvider>");
  return publish;
}

/** Last request to select a project itself. Each project view reacts only to its own. */
export function useProjectSelectionRequest(): ProjectSelectionRequest | null {
  return useContext(SelectionRequestContext);
}

/** Asks the view of a project to select the project itself (clears the ToDo selection). */
export function useRequestProjectSelection(): (projectId: number) => void {
  const request = useContext(RequestSelectionContext);
  if (!request) throw new Error("useRequestProjectSelection must be used inside <CurrentLocationProvider>");
  return request;
}
