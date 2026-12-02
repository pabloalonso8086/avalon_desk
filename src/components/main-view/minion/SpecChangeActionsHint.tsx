import { useTranslation } from "~/i18n";
import type { MacroTerminalBlock } from "./useMacroTerminal";

/** Why the Faro actions of a change are disabled. */
export function SpecChangeActionsHint({ block }: { block: MacroTerminalBlock }) {
  const t = useTranslation("specChangeActionsHint");
  return <p className="spec-change-actions__hint">{t(block)}</p>;
}
