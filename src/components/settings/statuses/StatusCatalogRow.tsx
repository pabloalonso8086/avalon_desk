import type { Status } from "~/lib/api/statuses";

/** One status of the catalog (name and description: data, not translated). Clicking it loads it in the form. */
export function StatusCatalogRow({
  status,
  selected,
  onSelect,
}: {
  status: Status;
  selected: boolean;
  onSelect: () => void;
}) {
  return (
    <tr
      className={selected ? "catalog__row catalog__row--selected" : "catalog__row"}
      tabIndex={0}
      onClick={onSelect}
      onKeyDown={(event) => {
        if (event.key === "Enter") onSelect();
      }}
    >
      <td className="catalog__cell--number">{status.position}</td>
      <td>{status.name}</td>
      <td className="catalog__cell--number">{status.priority}</td>
      <td>{status.description}</td>
    </tr>
  );
}
