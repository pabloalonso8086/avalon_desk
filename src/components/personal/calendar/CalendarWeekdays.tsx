import { useLanguage } from "~/i18n";
import { weekDays } from "./calendarDates";

/** Header row of the calendar: the names of the days, Monday to Sunday, in the UI language. */
export function CalendarWeekdays() {
  const { language } = useLanguage();
  return (
    <div className="calendar__weekdays" role="row">
      {weekDays().map((day) => (
        <span key={day.getDay()} className="calendar__weekday" role="columnheader">
          {day.toLocaleDateString(language, { weekday: "short" })}
        </span>
      ))}
    </div>
  );
}
