import type { TodoNode } from "~/lib/api/items";
import type { CalendarEntry } from "./PersonalCalendar";
import { CalendarItemCard } from "./CalendarItemCard";

/**
 * One day of the calendar: its number and a card per item whose deadline is that day.
 * Days of the previous and next months are muted; today is marked.
 */
export function CalendarDay({
  date,
  outside,
  today,
  entries,
  selectedKey,
  onSelect,
  onEdit,
}: {
  date: Date;
  /** The day belongs to the previous or next month. */
  outside: boolean;
  today: boolean;
  entries: CalendarEntry[];
  selectedKey: string | null;
  onSelect: (item: TodoNode) => void;
  onEdit: (item: TodoNode) => void;
}) {
  const className = ["calendar-day", outside && "calendar-day--outside", today && "calendar-day--today"]
    .filter(Boolean)
    .join(" ");
  return (
    <div className={className} role="gridcell" aria-current={today ? "date" : undefined}>
      <span className="calendar-day__number">{date.getDate()}</span>
      {entries.length > 0 && (
        <ul className="calendar-day__items">
          {entries.map((entry) => (
            <CalendarItemCard
              key={entry.node.key}
              item={entry.node}
              projectName={entry.projectName}
              selected={entry.node.key === selectedKey}
              onSelect={onSelect}
              onEdit={onEdit}
            />
          ))}
        </ul>
      )}
    </div>
  );
}
