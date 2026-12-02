import { splitFrontmatter } from "~/lib/api/specs";
import type { SpecChange } from "~/lib/api/specs";

/**
 * State of a Faro change (`estado` of its `proposal.md`): `borrador` waits for approval,
 * `aprobada` can be planned and implemented, `implementada` is done. A proposal without
 * `estado` counts as `borrador`, as in Faro.
 */
export type ChangeState = "borrador" | "aprobada" | "implementada";

const STATES: readonly ChangeState[] = ["borrador", "aprobada", "implementada"];

/** State of a change from its `proposal.md`. `null`: no proposal or an unknown state. */
export function changeState(change: SpecChange): ChangeState | null {
  const proposal = change.files.find((file) => file.path === "proposal.md");
  if (!proposal) return null;
  const { frontmatter } = splitFrontmatter(proposal.content);
  const match = frontmatter ? /^estado:[ \t]*["']?([^"'#\r\n]*?)["']?[ \t]*(?:#.*)?$/m.exec(frontmatter) : null;
  const value = match?.[1].trim() ?? "";
  if (value === "") return "borrador";
  return (STATES as readonly string[]).includes(value) ? (value as ChangeState) : null;
}

/**
 * Whether a slug can go in a command typed in the terminal: only the characters of a
 * Faro slug (no spaces, quotes nor control characters).
 */
export function isSafeSlug(slug: string): boolean {
  return /^[A-Za-z0-9][A-Za-z0-9._-]*$/.test(slug);
}

/**
 * Commands that Avalon types in the terminal for Claude Code. They are instructions for
 * Faro (in Spanish, its language), not UI text, so they are not translated.
 */
export const faroCommands = {
  /** Reviews the spec and gives a verdict (APTA / NO APTA). Read only. */
  review: (slug: string) => `/faro:revisar-spec ${slug}`,
  /**
   * The user approves the change. Faro checks the role and the open [CLARIFICAR], and the
   * approval is recorded with the git user of the person (never Claude) and pushed.
   */
  approve: (slug: string) =>
    `Apruebo el cambio de Faro ${slug}. Comprueba con harness.js role que puedo aprobar y que no quedan [CLARIFICAR] sin resolver; ` +
    `si es así, pon en su proposal.md estado: aprobada y aprobada_por: mi usuario de git (harness.js identity), ` +
    `actualiza su registro en tareas si lo tiene, valida con harness.js specs validar y haz commit y push a la rama. ` +
    `Si algo falla, no apruebes y dime por qué.`,
  /**
   * Creates the change from the notes of the macro, given as specs (an `@` file mention;
   * quoted because the path may contain spaces).
   */
  change: (slug: string, notesPath: string) => `/faro:cambio ${slug} Specs: @"${notesPath}"`,
  /** Plans (tasks.md) and implements an approved change. */
  apply: (slug: string) => `/faro:aplicar ${slug}`,
};
