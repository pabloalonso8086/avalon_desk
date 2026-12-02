import IconTerminal from "~icons/codicon/terminal";
import { useTranslation } from "~/i18n";

/** Codicon `terminal` at the start of the terminal panel bar. */
export function TerminalHeaderIcon() {
  const t = useTranslation("terminalHeaderIcon");
  return (
    <span className="terminal-header__item" title={t("label")} role="img" aria-label={t("label")}>
      <IconTerminal className="terminal-header__icon" aria-hidden="true" />
    </span>
  );
}
