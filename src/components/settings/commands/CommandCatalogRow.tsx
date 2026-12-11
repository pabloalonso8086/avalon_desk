import type { Command } from "~/lib/api/commands";

/** One command of the catalog (type and text: data, not translated). Clicking it loads it in the form. */
export function CommandCatalogRow({
  command,
  selected,
  onSelect,
}: {
  command: Command;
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
      <td>{command.command_type}</td>
      <td className="command-catalog__command" title={command.command}>
        {command.command}
      </td>
    </tr>
  );
}
