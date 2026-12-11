import { useTranslation } from "~/i18n";
import type { Command } from "~/lib/api/commands";
import { CommandCatalogRow } from "./CommandCatalogRow";

/** Catalog table of commands, shown below the command form. */
export function CommandCatalog({
  commands,
  selectedId,
  onSelect,
}: {
  commands: Command[];
  selectedId: number | null;
  onSelect: (id: number) => void;
}) {
  const t = useTranslation("commandCatalog");
  return (
    <section className="catalog">
      <h2 className="settings-panel__title">{t("title")}</h2>
      {commands.length === 0 ? (
        <p className="catalog__empty">{t("empty")}</p>
      ) : (
        <table className="catalog__table">
          <thead>
            <tr>
              <th>{t("type")}</th>
              <th>{t("command")}</th>
            </tr>
          </thead>
          <tbody>
            {commands.map((command) => (
              <CommandCatalogRow
                key={command.id}
                command={command}
                selected={command.id === selectedId}
                onSelect={() => onSelect(command.id)}
              />
            ))}
          </tbody>
        </table>
      )}
    </section>
  );
}
