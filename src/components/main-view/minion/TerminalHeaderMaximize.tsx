import IconScreenFull from "~icons/codicon/screen-full";
import IconScreenNormal from "~icons/codicon/screen-normal";
import { useTranslation } from "~/i18n";

/**
 * Button of the terminal panel bar that maximizes the terminal (codicon `screen-full`):
 * hides the ToDo column and takes the most height the separator allows. Maximized, it
 * shows `screen-normal` and restores both.
 */
export function TerminalHeaderMaximize({ maximized, onToggle }: { maximized: boolean; onToggle: () => void }) {
  const t = useTranslation("terminalHeaderMaximize");
  const label = maximized ? t("restore") : t("maximize");
  const Icon = maximized ? IconScreenNormal : IconScreenFull;
  return (
    <button type="button" className="terminal-header__button" title={label} aria-label={label} onClick={onToggle}>
      <Icon className="terminal-header__icon" aria-hidden="true" />
    </button>
  );
}
