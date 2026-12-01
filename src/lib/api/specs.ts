import { invoke, isTauri } from "@tauri-apps/api/core";

/** Error codes of `macro_specs` (`faro_specs.rs`); any other error is shown as is. */
export const SPECS_ERRORS = ["specs_no_github", "specs_no_faro", "github_no_account", "github_gh_not_found"] as const;
export type SpecsErrorCode = (typeof SPECS_ERRORS)[number];

/** One markdown file of a Faro change, relative to the change folder (or `decisions/…`). */
export type SpecFile = { path: string; content: string };

/** One Faro change of the macro (`changes/<slug>/` or `changes/archive/<slug>/`). */
export type SpecChange = { slug: string; archived: boolean; files: SpecFile[] };

/** Faro specs of a macro and the branch (or ref) they were read from. */
export type MacroSpecs = { reference: string; changes: SpecChange[] };

/** Reads the Faro specs of a macro from GitHub. Empty outside Tauri. */
export async function getMacroSpecs(macroId: number): Promise<MacroSpecs> {
  if (!isTauri()) return { reference: "", changes: [] };
  return invoke<MacroSpecs>("macro_specs", { macroId });
}

export function isSpecsErrorCode(code: string): code is SpecsErrorCode {
  return (SPECS_ERRORS as readonly string[]).includes(code);
}

/**
 * Splits the YAML frontmatter (`---` … `---` at the start) from the markdown body.
 * `frontmatter` is null when there is none.
 */
export function splitFrontmatter(text: string): { frontmatter: string | null; body: string } {
  const match = /^﻿?---\r?\n([\s\S]*?)\r?\n---[ \t]*(?:\r?\n|$)/.exec(text);
  if (!match) return { frontmatter: null, body: text };
  return { frontmatter: match[1], body: text.slice(match[0].length) };
}
