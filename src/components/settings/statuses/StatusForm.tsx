import { useState } from "react";
import type { FormEvent } from "react";
import { Button } from "~/components/form/Button";
import { FormMessage } from "~/components/form/FormMessage";
import { TextAreaField } from "~/components/form/TextAreaField";
import { TextField } from "~/components/form/TextField";
import { useTranslation } from "~/i18n";
import { updateStatusDescription } from "~/lib/api/statuses";
import type { Status } from "~/lib/api/statuses";

type Message = { kind: "success" | "error"; text: string };

/**
 * Form of a status, filled from the catalog. Name, order and priority are shown but cannot
 * be changed; the description is the only editable field, saved with "Update". Without a
 * status everything is disabled. The parent remounts it (via `key`) to load another status.
 */
export function StatusForm({ status, onSaved }: { status: Status | null; onSaved: (status: Status) => void }) {
  const t = useTranslation("statusForm");
  const [description, setDescription] = useState(status?.description ?? "");
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<Message | null>(null);

  const changed = status !== null && description.trim() !== status.description;

  async function save(event: FormEvent) {
    event.preventDefault();
    if (!status) return;
    setBusy(true);
    setMessage(null);
    try {
      const saved = await updateStatusDescription(status.id, description);
      setDescription(saved.description);
      setMessage({ kind: "success", text: t("saved") });
      onSaved(saved);
    } catch (reason) {
      setMessage({ kind: "error", text: `${t("errorGeneric")} ${String(reason)}` });
    } finally {
      setBusy(false);
    }
  }

  return (
    <form className="status-form" onSubmit={(event) => void save(event)}>
      <h2 className="settings-panel__title">{t("title")}</h2>
      {!status && <p className="status-form__note">{t("selectHint")}</p>}

      <div className="form-grid">
        <TextField label={t("name")} value={status?.name ?? ""} onChange={() => {}} disabled />
        <TextField label={t("position")} value={status ? String(status.position) : ""} onChange={() => {}} disabled />
        <TextField label={t("priority")} value={status ? String(status.priority) : ""} onChange={() => {}} disabled />
        <div className="status-form__description">
          <TextAreaField
            label={t("description")}
            value={description}
            onChange={setDescription}
            disabled={!status}
            rows={4}
          />
        </div>
      </div>

      <div className="form-actions">
        <Button type="submit" label={t("update")} disabled={busy || !changed} />
      </div>
      {message && <FormMessage kind={message.kind} text={message.text} />}
    </form>
  );
}
