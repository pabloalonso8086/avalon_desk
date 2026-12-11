import type { MouseEvent, ReactNode } from "react";

/**
 * Generic sidebar menu entry. Text that does not fit is cut with "..." (see .menu-item).
 * Receives already-translated text; it has no texts of its own. `children`, if any, go
 * below the label as extra lines (e.g. the info line of a project). `onContextMenu` opens
 * the entry's own context menu (the native one is never shown in the sidebar). `icon`, if
 * any, goes before the label, on its line; `trailing`, if any, at the right end of that line
 * (e.g. a button).
 */
export function MenuItem({
  label,
  active = false,
  onClick,
  onContextMenu,
  icon,
  trailing,
  children,
}: {
  label: string;
  active?: boolean;
  onClick?: () => void;
  onContextMenu?: (event: MouseEvent<HTMLDivElement>) => void;
  icon?: ReactNode;
  trailing?: ReactNode;
  children?: ReactNode;
}) {
  const className = ["menu-item", onClick ? "" : "menu-item--disabled", active ? "menu-item--active" : ""]
    .filter(Boolean)
    .join(" ");
  return (
    <div
      className={className}
      title={label}
      role="menuitem"
      tabIndex={onClick ? 0 : -1}
      aria-current={active ? "page" : undefined}
      aria-haspopup={onContextMenu ? "menu" : undefined}
      onClick={onClick}
      onContextMenu={onContextMenu}
      onKeyDown={
        onClick
          ? (event) => {
              if (event.key === "Enter" || event.key === " ") {
                event.preventDefault();
                onClick();
              }
            }
          : undefined
      }
    >
      {icon || trailing ? (
        <div className="menu-item__row">
          {icon}
          <div className="menu-item__label">{label}</div>
          {trailing && <div className="menu-item__trailing">{trailing}</div>}
        </div>
      ) : (
        <div className="menu-item__label">{label}</div>
      )}
      {children}
    </div>
  );
}
