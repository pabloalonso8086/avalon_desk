import { Button } from "~/components/form/Button";
import { useTranslation } from "~/i18n";
import type { SpecChange } from "~/lib/api/specs";
import { changeState, faroCommands } from "~/lib/faro";
import { SpecChangeActionsHint } from "./SpecChangeActionsHint";
import { useMacroTerminal } from "./useMacroTerminal";

/** Macro whose Faro specs are shown, and its repo (where its terminal runs). */
export type SpecsTarget = { projectId: number; macroId: number; repoId: number | null };

/**
 * Faro actions of an active change, typed in the terminal of the macro for Claude Code:
 * review the spec (`/faro:revisar-spec`), approve it (only in `borrador`) and apply it
 * (`/faro:aplicar`, only when `aprobada`). Disabled while Claude Code cannot take orders;
 * the hint tells why.
 */
export function SpecChangeActions({ change, target }: { change: SpecChange; target: SpecsTarget }) {
  const t = useTranslation("specChangeActions");
  const { block, send } = useMacroTerminal(target.projectId, target.macroId, target.repoId);
  const state = changeState(change);
  const ready = block === null;

  function run(line: string) {
    send(line).catch((error: unknown) => console.error("Could not send the Faro command", error));
  }

  return (
    <div className="spec-change-actions">
      <div className="spec-change-actions__buttons">
        <Button
          variant="secondary"
          label={t("review")}
          disabled={!ready}
          onClick={() => run(faroCommands.review(change.slug))}
        />
        <Button
          label={t("approve")}
          disabled={!ready || state !== "borrador"}
          onClick={() => run(faroCommands.approve(change.slug))}
        />
        <Button
          variant="secondary"
          label={t("apply")}
          disabled={!ready || state !== "aprobada"}
          onClick={() => run(faroCommands.apply(change.slug))}
        />
      </div>
      {block && <SpecChangeActionsHint block={block} />}
    </div>
  );
}
