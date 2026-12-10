import { FormField } from "./FormField";

/** Labelled text input. Receives already-translated texts. */
export function TextField({
  label,
  value,
  onChange,
  hint,
  placeholder,
  autoFocus,
  disabled,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
  hint?: string;
  placeholder?: string;
  autoFocus?: boolean;
  disabled?: boolean;
}) {
  return (
    <FormField label={label} hint={hint}>
      <input
        className="form-input"
        type="text"
        value={value}
        placeholder={placeholder}
        autoFocus={autoFocus}
        disabled={disabled}
        onChange={(event) => onChange(event.target.value)}
      />
    </FormField>
  );
}
