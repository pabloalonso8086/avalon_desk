import IconTerminal from "~icons/codicon/terminal";
import { useTerminals } from "~/components/terminals/TerminalsProvider";
import { useTranslation } from "~/i18n";
import { NewTerminalButton } from "./NewTerminalButton";
import { TerminalMenuItem } from "./TerminalMenuItem";

/**
 * Running terminals, below the project list: a glance at how many there are. The "+"
 * of the title opens a new one. Scrolls vertically when it overflows.
 */
export function TerminalMenu() {
  const t = useTranslation("terminalMenu");
  const { terminals, error } = useTerminals();

  return (
    <div className="terminal-menu">
      <div className="terminal-menu__header">
        <span className="terminal-menu__title">
          <IconTerminal />
          <span className="terminal-menu__title-text">{t("title")}</span>
        </span>
        <NewTerminalButton />
      </div>
      {error && <p className="terminal-menu__error">{t("error")}</p>}
      <ul className="terminal-menu__list">
        {terminals.length === 0 ? (
          <li className="terminal-menu__empty">{t("empty")}</li>
        ) : (
          terminals.map((session) => <TerminalMenuItem key={session.repoId} session={session} />)
        )}
      </ul>
    </div>
  );
}
