import { invoke, isTauri } from "@tauri-apps/api/core";

/** How many projects, epics and macros there are, closed ones included. */
export type DashboardCounts = {
  projects: number;
  epics: number;
  macros: number;
};

/** Totals for the Home dashboard. Zero outside Tauri. */
export async function getDashboardCounts(): Promise<DashboardCounts> {
  if (!isTauri()) return { projects: 0, epics: 0, macros: 0 };
  return invoke<DashboardCounts>("get_dashboard_counts");
}
