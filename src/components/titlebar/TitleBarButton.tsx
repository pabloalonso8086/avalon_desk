import type { ReactNode } from "react";

/**
 * Small toggle button of the title bar (e.g. show/hide a column), VS Code style.
 * Receives an already-translated label; it has no texts of its own.
 */
export function TitleBarButton({
  label,
  pressed,
  onClick,
  children,
}: {
  label: string;
  pressed: boolean;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      className="title-bar-button"
      aria-label={label}
      aria-pressed={pressed}
      title={label}
      onClick={onClick}
    >
      {children}
    </button>
  );
}
