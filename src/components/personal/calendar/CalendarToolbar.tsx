import IconToday from "~icons/lucide/calendar-check";
import IconNext from "~icons/lucide/chevron-right";
import IconPrevious from "~icons/lucide/chevron-left";
import { useLanguage, useTranslation } from "~/i18n";
import type { CalendarMonth } from "./calendarDates";
import { CalendarNavButton } from "./CalendarNavButton";

/**
 * Top bar of the calendar: the month shown (in the UI language) and buttons to go to the
 * previous month, the current one and the next one.
 */
export function CalendarToolbar({
  month,
  onPrevious,
  onToday,
  onNext,
}: {
  month: CalendarMonth;
  onPrevious: () => void;
  onToday: () => void;
  onNext: () => void;
}) {
  const t = useTranslation("calendarToolbar");
  const { language } = useLanguage();
  const title = new Date(month.year, month.month, 1).toLocaleDateString(language, { month: "long", year: "numeric" });
  return (
    <div className="calendar__toolbar">
      <h2 className="calendar__title">{title}</h2>
      <div className="todo-toolbar__actions" role="toolbar" aria-label={t("label")}>
        <CalendarNavButton label={t("previous")} onClick={onPrevious}>
          <IconPrevious aria-hidden="true" />
        </CalendarNavButton>
        <CalendarNavButton label={t("today")} onClick={onToday}>
          <IconToday aria-hidden="true" />
        </CalendarNavButton>
        <CalendarNavButton label={t("next")} onClick={onNext}>
          <IconNext aria-hidden="true" />
        </CalendarNavButton>
      </div>
    </div>
  );
}
