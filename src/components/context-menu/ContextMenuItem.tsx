import type { ReactNode } from "react";

/**
 * One option of a `ContextMenu`. Receives already-translated text and, optionally, an
 * icon shown to the left of it. Choosing it runs `onSelect` and closes the menu
 * (`onClose`).
 */
export function ContextMenuItem({
  label,
  icon,
  disabled = false,
  onSelect,
  onClose,
}: {
  label: string;
  icon?: ReactNode;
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
        {icon}
        <span className="context-menu-item__label">{label}</span>
      </button>
    </li>
  );
}
