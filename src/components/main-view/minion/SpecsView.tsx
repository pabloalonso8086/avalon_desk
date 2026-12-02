import { useEffect, useState } from "react";
import { useTranslation } from "~/i18n";
import { getMacroSpecs, isSpecsErrorCode } from "~/lib/api/specs";
import type { MacroSpecs } from "~/lib/api/specs";
import { SpecChange } from "./SpecChange";
import type { SpecsTarget } from "./SpecChangeActions";

type LoadState = { kind: "loading" } | { kind: "error"; error: string } | { kind: "ready"; specs: MacroSpecs };

/**
 * Faro specs of a macro (read only), read from GitHub: the change folder of the macro
 * (proposal, design, spec deltas, tasks) and its ADR, with the Faro actions of each active
 * change (sent to the terminal of the macro). Mount it with `key` per macro.
 */
export function SpecsView({ projectId, macroId, repoId }: SpecsTarget) {
  const t = useTranslation("specsView");
  const [state, setState] = useState<LoadState>({ kind: "loading" });

  useEffect(() => {
    let cancelled = false;
    getMacroSpecs(macroId)
      .then((specs) => {
        if (!cancelled) setState({ kind: "ready", specs });
      })
      .catch((error: unknown) => {
        if (!cancelled) setState({ kind: "error", error: String(error) });
      });
    return () => {
      cancelled = true;
    };
  }, [macroId]);

  if (state.kind === "loading") return <p className="specs-view__message">{t("loading")}</p>;
  if (state.kind === "error") {
    return (
      <p className="specs-view__message specs-view__message--error">
        {isSpecsErrorCode(state.error) ? t(state.error) : `${t("loadError")}: ${state.error}`}
      </p>
    );
  }

  const { reference, changes } = state.specs;
  return (
    <div className="specs-view">
      {reference && (
        <p className="specs-view__reference">
          {t("reference")} <code>{reference}</code>
        </p>
      )}
      {changes.length === 0 ? (
        <p className="specs-view__message">{t("empty")}</p>
      ) : (
        changes.map((change) => <SpecChange key={change.slug} change={change} target={{ projectId, macroId, repoId }} />)
      )}
    </div>
  );
}
