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
  /** Repo whose items the ToDo shows (chosen in the sidebar). Null: all the items. */
  repoId: number | null;
  /** Selects an item by key, or the project itself with null. */
  select: (key: string | null) => void;
};

const LocationContext = createContext<CurrentLocation | null>(null);
const PublishContext = createContext<((location: CurrentLocation | null) => void) | null>(null);

/** Repo of a selection request: its id and its local folder (null without folder). */
export type SelectionRepo = { id: number; path: string | null };

/**
 * Request from the sidebar to a project view. Without `repo`: show all the ToDo items and
 * select the project itself. With `repo`: show only the items of that repo and select the
 * macro of the branch checked out in its folder. `seq` changes on every request, so
 * repeating it is noticed.
 */
export type ProjectSelectionRequest = { projectId: number; repo: SelectionRepo | null; seq: number };

const SelectionRequestContext = createContext<ProjectSelectionRequest | null>(null);
type RequestSelection = (projectId: number, repo?: SelectionRepo | null) => void;

const RequestSelectionContext = createContext<RequestSelection | null>(null);

/**
 * Shares the location of the active project view with the title bar and the sidebar, and
 * lets the sidebar ask a project view to select the project itself or one of its repos.
 * Setters and values go in separate contexts, so who only writes does not re-render.
 */
export function CurrentLocationProvider({ children }: { children: ReactNode }) {
  const [location, setLocation] = useState<CurrentLocation | null>(null);
  const [request, setRequest] = useState<ProjectSelectionRequest | null>(null);
  const requestSelection = useCallback(
    (projectId: number, repo: SelectionRepo | null = null) =>
      setRequest((previous) => ({ projectId, repo, seq: (previous?.seq ?? 0) + 1 })),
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

/**
 * Asks the view of a project to select the project itself (all the ToDo items), or, with
 * `repo`, to show only the items of that repo and select the macro of its current branch.
 */
export function useRequestProjectSelection(): RequestSelection {
  const request = useContext(RequestSelectionContext);
  if (!request) throw new Error("useRequestProjectSelection must be used inside <CurrentLocationProvider>");
  return request;
}
