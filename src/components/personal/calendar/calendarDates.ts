import { toDateInput } from "~/lib/format";

/** A month of the calendar. `month` is 0-based, as in `Date`. */
export type CalendarMonth = { year: number; month: number };

export function currentMonth(): CalendarMonth {
  const today = new Date();
  return { year: today.getFullYear(), month: today.getMonth() };
}

/** The month `offset` months away (negative: before). */
export function shiftMonth({ year, month }: CalendarMonth, offset: number): CalendarMonth {
  const date = new Date(year, month + offset, 1);
  return { year: date.getFullYear(), month: date.getMonth() };
}

/** Local day of a date as `YYYY-MM-DD`: the same key as a deadline (see `deadlineKey`). */
export function dayKey(date: Date): string {
  return toDateInput(Math.floor(date.getTime() / 1000));
}

/** Day of a deadline (Unix seconds at local midnight) as `YYYY-MM-DD`. */
export function deadlineKey(deadline: number): string {
  return toDateInput(deadline);
}

/**
 * Days shown for a month, in whole weeks from Monday to Sunday: the days of the month
 * plus those of the previous and next months that complete its first and last weeks.
 */
export function monthDays({ year, month }: CalendarMonth): Date[] {
  const first = new Date(year, month, 1);
  const lead = (first.getDay() + 6) % 7; // Days before it since Monday.
  const length = new Date(year, month + 1, 0).getDate();
  const total = Math.ceil((lead + length) / 7) * 7;
  return Array.from({ length: total }, (_, index) => new Date(year, month, 1 - lead + index));
}

/** Monday to Sunday of any week, to name the columns. */
export function weekDays(): Date[] {
  // 1 January 2024 was a Monday.
  return Array.from({ length: 7 }, (_, index) => new Date(2024, 0, 1 + index));
}
