import IconSquare from "~icons/lucide/square";
import IconSquareCheckBig from "~icons/lucide/square-check-big";

/**
 * Reusable checkbox drawn with Lucide icons: `square` unchecked, `square-check-big` checked.
 * It is a `button` with `role="checkbox"`, so it is focusable and toggles with click,
 * Space or Enter. Receives already-translated texts; it has no texts of its own.
 */
export function CheckboxField({
  label,
  checked,
  onChange,
  disabled = false,
  hint,
}: {
  label: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
  disabled?: boolean;
  /** Optional help text under the label. */
  hint?: string;
}) {
  const Icon = checked ? IconSquareCheckBig : IconSquare;
  return (
    <button
      type="button"
      role="checkbox"
      aria-checked={checked}
      className={checked ? "checkbox-field checkbox-field--checked" : "checkbox-field"}
      disabled={disabled}
      onClick={() => onChange(!checked)}
    >
      <Icon className="checkbox-field__icon" aria-hidden="true" />
      <span className="checkbox-field__text">
        <span className="checkbox-field__label">{label}</span>
        {hint && <span className="checkbox-field__hint">{hint}</span>}
      </span>
    </button>
  );
}
