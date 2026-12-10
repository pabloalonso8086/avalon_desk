import { useEffect, useState } from "react";
import { FormMessage } from "~/components/form/FormMessage";
import { useTranslation } from "~/i18n";
import { listStatuses } from "~/lib/api/statuses";
import type { Status } from "~/lib/api/statuses";
import { StatusCatalog } from "./StatusCatalog";
import { StatusForm } from "./StatusForm";

/**
 * "Statuses" setting: status form on top, catalog below. Clicking a status in the catalog
 * loads it in the form, where only its description can be changed. Stored in the database
 * (`statuses` table). Names and descriptions are data, never translated.
 */
export function StatusSettings() {
  const t = useTranslation("statusSettings");
  const [statuses, setStatuses] = useState<Status[]>([]);
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    listStatuses()
      .then((list) => {
        if (!cancelled) setStatuses(list);
      })
      .catch((reason: unknown) => {
        if (!cancelled) setError(String(reason));
      });
    return () => {
      cancelled = true;
    };
  }, []);

  const selected = statuses.find((status) => status.id === selectedId) ?? null;

  function saved(status: Status) {
    setStatuses((list) => list.map((current) => (current.id === status.id ? status : current)));
  }

  return (
    <div className="settings-panel">
      {error && <FormMessage kind="error" text={`${t("loadError")} ${error}`} />}
      <StatusForm key={selectedId ?? "none"} status={selected} onSaved={saved} />
      <StatusCatalog statuses={statuses} selectedId={selectedId} onSelect={setSelectedId} />
    </div>
  );
}
