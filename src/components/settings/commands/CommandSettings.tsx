import { useEffect, useState } from "react";
import { FormMessage } from "~/components/form/FormMessage";
import { useTranslation } from "~/i18n";
import { listCommands, listCommandTypes } from "~/lib/api/commands";
import type { Command, CommandType } from "~/lib/api/commands";
import { CommandCatalog } from "./CommandCatalog";
import { CommandForm } from "./CommandForm";

/**
 * "Commands" setting: command form on top, catalog below. Clicking a command in the
 * catalog loads it in the form to update or delete it. Stored in the database
 * (`commands`, `command_types`). Types and commands are data, never translated.
 */
export function CommandSettings() {
  const t = useTranslation("commandSettings");
  const [types, setTypes] = useState<CommandType[]>([]);
  const [commands, setCommands] = useState<Command[]>([]);
  const [selectedId, setSelectedId] = useState<number | null>(null);
  // Remounts the form to load another command or an empty one. Not changed after saving,
  // so the form keeps its message and a new command simply goes on in edit mode.
  const [formVersion, setFormVersion] = useState(0);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    Promise.all([listCommandTypes(), listCommands()])
      .then(([typeList, commandList]) => {
        if (cancelled) return;
        setTypes(typeList);
        setCommands(commandList);
      })
      .catch((reason: unknown) => {
        if (!cancelled) setError(String(reason));
      });
    return () => {
      cancelled = true;
    };
  }, []);

  const selected = commands.find((command) => command.id === selectedId) ?? null;

  function saved(command: Command) {
    setCommands((list) =>
      list.some((current) => current.id === command.id)
        ? list.map((current) => (current.id === command.id ? command : current))
        : [...list, command],
    );
    setSelectedId(command.id);
  }

  function select(id: number) {
    setSelectedId(id);
    setFormVersion((version) => version + 1);
  }

  function deleted(id: number) {
    setCommands((list) => list.filter((command) => command.id !== id));
    showNewForm();
  }

  function showNewForm() {
    setSelectedId(null);
    setFormVersion((version) => version + 1);
  }

  return (
    <div className="settings-panel">
      {error && <FormMessage kind="error" text={`${t("loadError")} ${error}`} />}
      <CommandForm
        key={formVersion}
        command={selected}
        types={types}
        onSaved={saved}
        onDeleted={deleted}
        onNew={showNewForm}
      />
      <CommandCatalog commands={commands} selectedId={selectedId} onSelect={select} />
    </div>
  );
}
