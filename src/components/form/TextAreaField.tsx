import { FormField } from "./FormField";

/** Labelled multi-line text input. Receives already-translated texts. */
export function TextAreaField({
  label,
  value,
  onChange,
  hint,
  placeholder,
  rows = 3,
  disabled,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
  hint?: string;
  placeholder?: string;
  rows?: number;
  disabled?: boolean;
}) {
  return (
    <FormField label={label} hint={hint}>
      <textarea
        className="form-input form-input--multiline"
        value={value}
        placeholder={placeholder}
        rows={rows}
        disabled={disabled}
        onChange={(event) => onChange(event.target.value)}
      />
    </FormField>
  );
}
