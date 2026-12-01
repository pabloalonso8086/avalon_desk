/**
 * One option of a `ContextMenu`. Receives already-translated text. Choosing it runs
 * `onSelect` and closes the menu (`onClose`).
 */
export function ContextMenuItem({
  label,
  disabled = false,
  onSelect,
  onClose,
}: {
  label: string;
  disabled?: boolean;
  onSelect: () => void;
  onClose: () => void;
}) {
  return (
    <li role="none">
      <button
        type="button"
        className="context-menu-item"
        role="menuitem"
        disabled={disabled}
        onClick={() => {
          onClose();
          onSelect();
        }}
      >
        {label}
      </button>
    </li>
  );
}
