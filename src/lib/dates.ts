import { differenceInCalendarDays, format, parseISO } from "date-fns";
import { srLatn } from "date-fns/locale/sr-Latn";

export function todayIso(): string {
  return format(new Date(), "yyyy-MM-dd");
}

export function formatLongDate(isoDate: string): string {
  return format(parseISO(isoDate), "d. MMMM yyyy.", { locale: srLatn });
}

export function formatShortDate(isoDate: string): string {
  return format(parseISO(isoDate), "d. MMM", { locale: srLatn });
}

export function daysUntil(isoDate: string): number {
  return differenceInCalendarDays(parseISO(isoDate), new Date());
}

export function relativeDayLabel(isoDate: string): string {
  const days = daysUntil(isoDate);
  if (days === 0) return "Danas";
  if (days === 1) return "Sutra";
  if (days === -1) return "Juče";
  if (days > 1) return `Za ${days} dana`;
  return `Pre ${Math.abs(days)} dana`;
}
