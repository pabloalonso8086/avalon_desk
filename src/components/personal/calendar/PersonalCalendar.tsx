import { useMemo, useState } from "react";
import { useTranslation } from "~/i18n";
import type { TodoNode } from "~/lib/api/items";
import { allPersonalItems } from "../usePersonalTree";
import type { PersonalProject } from "../usePersonalTree";
import { CalendarDay } from "./CalendarDay";
import { currentMonth, dayKey, deadlineKey, monthDays, shiftMonth } from "./calendarDates";
import { CalendarToolbar } from "./CalendarToolbar";
import { CalendarWeekdays } from "./CalendarWeekdays";

/** Item shown in a day of the calendar, with the name of its project. */
export type CalendarEntry = { node: TodoNode; projectName: string };

/**
 * Right column of the Personal view: a month calendar (weeks from Monday) where each day
 * shows a card per epic, macro or task whose deadline is that day, of any project.
 * Opens on the current month.
 */
export function PersonalCalendar({
  projects,
  selectedKey,
  onSelect,
  onEdit,
}: {
  projects: PersonalProject[];
  selectedKey: string | null;
  onSelect: (item: TodoNode) => void;
  onEdit: (item: TodoNode) => void;
}) {
  const t = useTranslation("personalCalendar");
  const [month, setMonth] = useState(currentMonth);

  // Items by day of their deadline.
  const byDay = useMemo(() => {
    const names = new Map(projects.map((project) => [project.projectId, project.projectName]));
    const days = new Map<string, CalendarEntry[]>();
    for (const { projectId, node } of allPersonalItems(projects)) {
      if (node.deadline === null) continue;
      const key = deadlineKey(node.deadline);
      const entry = { node, projectName: names.get(projectId) ?? "" };
      const list = days.get(key);
      if (list) list.push(entry);
      else days.set(key, [entry]);
    }
    return days;
  }, [projects]);

  const days = monthDays(month);
  const todayKey = dayKey(new Date());

  return (
    <div className="calendar">
      <CalendarToolbar
        month={month}
        onPrevious={() => setMonth((current) => shiftMonth(current, -1))}
        onToday={() => setMonth(currentMonth())}
        onNext={() => setMonth((current) => shiftMonth(current, 1))}
      />
      <div className="calendar__grid" role="grid" aria-label={t("label")}>
        <CalendarWeekdays />
        <div className="calendar__days" style={{ gridTemplateRows: `repeat(${days.length / 7}, minmax(0, 1fr))` }}>
          {days.map((date) => {
            const key = dayKey(date);
            return (
              <CalendarDay
                key={key}
                date={date}
                outside={date.getMonth() !== month.month}
                today={key === todayKey}
                entries={byDay.get(key) ?? []}
                selectedKey={selectedKey}
                onSelect={onSelect}
                onEdit={onEdit}
              />
            );
          })}
        </div>
      </div>
    </div>
  );
}
