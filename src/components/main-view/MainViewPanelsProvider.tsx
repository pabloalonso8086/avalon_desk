import { createContext, useCallback, useContext, useEffect, useMemo, useState } from "react";
import type { ReactNode } from "react";
import { DEFAULT_MAIN_VIEW_LAYOUT, getSettings, setMainViewPanels } from "~/lib/api/settings";
import type { MainViewLayout } from "~/lib/api/settings";

type MainViewPanels = {
  todoVisible: boolean;
  explorerVisible: boolean;
  toggleTodo: () => void;
  toggleExplorer: () => void;
};

const MainViewPanelsContext = createContext<MainViewPanels | null>(null);

/**
 * Which side columns of the project view are visible (ToDo on the left, file explorer
 * on the right). One state for every project, stored in `settings.json` (`layout.main_view`).
 */
export function MainViewPanelsProvider({ children }: { children: ReactNode }) {
  const [layout, setLayout] = useState<MainViewLayout>(DEFAULT_MAIN_VIEW_LAYOUT);

  useEffect(() => {
    let cancelled = false;
    getSettings()
      .then((settings) => {
        if (!cancelled) setLayout(settings.layout.main_view);
      })
      .catch((error: unknown) => console.error("Could not load the project view layout", error));
    return () => {
      cancelled = true;
    };
  }, []);

  const change = useCallback((next: MainViewLayout) => {
    setLayout(next);
    setMainViewPanels(next).catch((error: unknown) => console.error("Could not save the project view layout", error));
  }, []);

  const value = useMemo<MainViewPanels>(
    () => ({
      todoVisible: layout.todo_visible,
      explorerVisible: layout.explorer_visible,
      toggleTodo: () => change({ ...layout, todo_visible: !layout.todo_visible }),
      toggleExplorer: () => change({ ...layout, explorer_visible: !layout.explorer_visible }),
    }),
    [layout, change],
  );

  return <MainViewPanelsContext.Provider value={value}>{children}</MainViewPanelsContext.Provider>;
}

export function useMainViewPanels(): MainViewPanels {
  const context = useContext(MainViewPanelsContext);
  if (!context) throw new Error("useMainViewPanels must be used inside <MainViewPanelsProvider>");
  return context;
}
