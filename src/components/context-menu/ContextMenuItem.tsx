import type { ReactNode } from "react";

/**
 * One option of a `ContextMenu`. Receives already-translated text and, optionally, an
 * icon shown to the left of it. Choosing it runs `onSelect` and closes the menu
 * (`onClose`). `className` adds a modifier (e.g. another color).
 */
export function ContextMenuItem({
  label,
  icon,
  disabled = false,
  className,
  onSelect,
  onClose,
}: {
  label: string;
  icon?: ReactNode;
  disabled?: boolean;
  className?: string;
  onSelect: () => void;
  onClose: () => void;
}) {
  return (
    <li role="none">
      <button
        type="button"
        className={className ? `context-menu-item ${className}` : "context-menu-item"}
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
