import { invoke, isTauri } from "@tauri-apps/api/core";
import { DEFAULT_THEME } from "~/styles/themes";

/** Size of a resizable panel, in pixels (`settings.json`). */
export type PanelSize = {
  width: number;
  default_width: number;
  min_width: number;
  max_width: number;
};

/** Side columns of the project view that are visible. One state for every project. */
export type MainViewLayout = {
  todo_visible: boolean;
  explorer_visible: boolean;
};

/** "General" setting of the Settings view. */
export type GeneralSettings = {
  /** Hide `main`, `develop` and `master` from the branch list of the item popup. On by default. */
  hide_main_branches: boolean;
};

/** GitHub synchronization. Only editable in `settings.json` for now. */
export type GithubSettings = {
  /** Minutes between two automatic synchronizations. 0: only at startup. */
  sync_interval_minutes: number;
};

/** Settings stored in `settings.json`, next to the executable. */
export type AppSettings = {
  /** Interface theme. May be unknown if `settings.json` was edited by hand. */
  theme: string;
  general: GeneralSettings;
  layout: {
    sidebar: PanelSize;
    main_view: MainViewLayout;
  };
  github: GithubSettings;
};

/** Same defaults as the backend. Used until settings load, and outside Tauri. */
export const DEFAULT_SIDEBAR_SIZE: PanelSize = {
  width: 240,
  default_width: 240,
  min_width: 180,
  max_width: 480,
};

export const DEFAULT_MAIN_VIEW_LAYOUT: MainViewLayout = { todo_visible: true, explorer_visible: true };

export const DEFAULT_GENERAL_SETTINGS: GeneralSettings = { hide_main_branches: true };

export const DEFAULT_GITHUB_SETTINGS: GithubSettings = { sync_interval_minutes: 15 };

export async function getSettings(): Promise<AppSettings> {
  if (!isTauri()) {
    return {
      theme: DEFAULT_THEME,
      general: DEFAULT_GENERAL_SETTINGS,
      layout: { sidebar: DEFAULT_SIDEBAR_SIZE, main_view: DEFAULT_MAIN_VIEW_LAYOUT },
      github: DEFAULT_GITHUB_SETTINGS,
    };
  }
  return invoke<AppSettings>("get_settings");
}

/** Saves the sidebar width. The backend clamps it to its limits and returns the stored size. */
export async function setSidebarWidth(width: number): Promise<PanelSize | null> {
  if (!isTauri()) return null;
  return invoke<PanelSize>("set_sidebar_width", { width: Math.round(width) });
}

/** Saves whether the main branches are hidden in the item popup. Returns the stored value (null outside Tauri). */
export async function setHideMainBranches(hide: boolean): Promise<boolean | null> {
  if (!isTauri()) return null;
  return invoke<boolean>("set_hide_main_branches", { hide });
}

/** Saves the interface theme in `settings.json`. Returns the stored one (null outside Tauri). */
export async function setTheme(theme: string): Promise<string | null> {
  if (!isTauri()) return null;
  return invoke<string>("set_theme", { theme });
}

/** Saves which side columns of the project view are visible. Returns the stored state (null outside Tauri). */
export async function setMainViewPanels(layout: MainViewLayout): Promise<MainViewLayout | null> {
  if (!isTauri()) return null;
  return invoke<MainViewLayout>("set_main_view_panels", {
    todoVisible: layout.todo_visible,
    explorerVisible: layout.explorer_visible,
  });
}
