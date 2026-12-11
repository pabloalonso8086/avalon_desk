import { FormField } from "~/components/form/FormField";
import { useTranslation } from "~/i18n";
import type { CommandType } from "~/lib/api/commands";

/** Dropdown with the command types (`command_types`). Their names are data: not translated. */
export function CommandTypeSelect({
  types,
  value,
  onChange,
}: {
  types: CommandType[];
  value: number | null;
  onChange: (typeId: number) => void;
}) {
  const t = useTranslation("commandTypeSelect");
  return (
    <FormField label={t("label")}>
      <select className="form-input" value={value ?? ""} onChange={(event) => onChange(Number(event.target.value))}>
        {types.map((type) => (
          <option key={type.id} value={type.id}>
            {type.name}
          </option>
        ))}
      </select>
    </FormField>
  );
}
