import { useTranslation } from "~/i18n";
import type { Status } from "~/lib/api/statuses";
import { StatusCatalogRow } from "./StatusCatalogRow";

/** Catalog table of statuses, in life-cycle order, shown below the status form. */
export function StatusCatalog({
  statuses,
  selectedId,
  onSelect,
}: {
  statuses: Status[];
  selectedId: number | null;
  onSelect: (id: number) => void;
}) {
  const t = useTranslation("statusCatalog");
  return (
    <section className="catalog">
      <h2 className="settings-panel__title">{t("title")}</h2>
      {statuses.length === 0 ? (
        <p className="catalog__empty">{t("empty")}</p>
      ) : (
        <table className="catalog__table">
          <thead>
            <tr>
              <th className="catalog__cell--number">{t("position")}</th>
              <th>{t("name")}</th>
              <th className="catalog__cell--number">{t("priority")}</th>
              <th>{t("description")}</th>
            </tr>
          </thead>
          <tbody>
            {statuses.map((status) => (
              <StatusCatalogRow
                key={status.id}
                status={status}
                selected={status.id === selectedId}
                onSelect={() => onSelect(status.id)}
              />
            ))}
          </tbody>
        </table>
      )}
    </section>
  );
}
