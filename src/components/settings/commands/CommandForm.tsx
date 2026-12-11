import { useState } from "react";
import type { FormEvent } from "react";
import { Button } from "~/components/form/Button";
import { CheckboxField } from "~/components/form/CheckboxField";
import { FormMessage } from "~/components/form/FormMessage";
import { TextField } from "~/components/form/TextField";
import { useTranslation } from "~/i18n";
import { createCommand, deleteCommand, updateCommand } from "~/lib/api/commands";
import type { Command, CommandType } from "~/lib/api/commands";
import { CommandTypeSelect } from "./CommandTypeSelect";

type Message = { kind: "success" | "error"; text: string };

/**
 * Form of a command: type (dropdown from `command_types`), command text and whether it
 * is sent as soon as it is picked in the terminal (unchecked by default). Empty, it
 * creates a command; filled from the catalog, it updates or deletes it. The parent
 * remounts it (via `key`) to load another command.
 */
export function CommandForm({
  command,
  types,
  onSaved,
  onDeleted,
  onNew,
}: {
  command: Command | null;
  types: CommandType[];
  onSaved: (command: Command) => void;
  onDeleted: (id: number) => void;
  onNew: () => void;
}) {
  const t = useTranslation("commandForm");
  const [typeId, setTypeId] = useState<number | null>(command?.command_type_id ?? null);
  const [text, setText] = useState(command?.command ?? "");
  const [immediatelySend, setImmediatelySend] = useState(command?.immediately_send ?? false);
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<Message | null>(null);

  // Until the user picks one, the first type.
  const selectedTypeId = typeId ?? types[0]?.id ?? null;
  const canSave = !busy && selectedTypeId !== null && text.trim() !== "";

  function errorText(code: string): string {
    if (code === "command_required") return t("errorCommandRequired");
    if (code === "command_type_unknown") return t("errorTypeUnknown");
    return `${t("errorGeneric")} ${code}`;
  }

  async function save(event: FormEvent) {
    event.preventDefault();
    if (!canSave || selectedTypeId === null) return;
    setBusy(true);
    setMessage(null);
    try {
      const input = { command_type_id: selectedTypeId, command: text, immediately_send: immediatelySend };
      const saved = command ? await updateCommand(command.id, input) : await createCommand(input);
      setText(saved.command);
      setMessage({ kind: "success", text: t("saved") });
      onSaved(saved);
    } catch (reason) {
      setMessage({ kind: "error", text: errorText(String(reason)) });
    } finally {
      setBusy(false);
    }
  }

  async function remove() {
    if (!command) return;
    setBusy(true);
    setMessage(null);
    try {
      await deleteCommand(command.id);
      onDeleted(command.id);
    } catch (reason) {
      setMessage({ kind: "error", text: errorText(String(reason)) });
      setBusy(false);
    }
  }

  return (
    <form className="command-form" onSubmit={(event) => void save(event)}>
      <h2 className="settings-panel__title">{command ? t("titleEdit") : t("titleNew")}</h2>

      <div className="form-grid">
        <CommandTypeSelect types={types} value={selectedTypeId} onChange={setTypeId} />
        <TextField label={t("command")} value={text} onChange={setText} />
      </div>
      <CheckboxField
        label={t("immediatelySend")}
        hint={t("immediatelySendHint")}
        checked={immediatelySend}
        onChange={setImmediatelySend}
      />

      <div className="form-actions">
        <Button type="submit" label={command ? t("update") : t("create")} disabled={!canSave} />
        {command && <Button variant="secondary" label={t("delete")} onClick={() => void remove()} disabled={busy} />}
        {command && <Button variant="secondary" label={t("new")} onClick={onNew} disabled={busy} />}
      </div>
      {message && <FormMessage kind={message.kind} text={message.text} />}
    </form>
  );
}
