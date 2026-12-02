import IconGithub from "~icons/codicon/github-alt";
import { useTranslation } from "~/i18n";

/** Repository of the shown terminal: GitHub icon and its name (user data, not translated). */
export function TerminalHeaderRepo({ name }: { name: string }) {
  const t = useTranslation("terminalHeaderRepo");
  return (
    <span className="terminal-header__item" title={`${t("label")}: ${name}`}>
      <IconGithub className="terminal-header__icon" aria-hidden="true" />
      <span className="terminal-header__text">{name}</span>
    </span>
  );
}
