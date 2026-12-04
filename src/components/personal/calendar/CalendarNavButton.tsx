import type { ReactNode } from "react";

/** Icon-only button of the calendar bar. `label` (already translated) is its tooltip and accessible name. */
export function CalendarNavButton({
  label,
  onClick,
  children,
}: {
  label: string;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button type="button" className="todo-toolbar__button" title={label} aria-label={label} onClick={onClick}>
      {children}
    </button>
  );
}
