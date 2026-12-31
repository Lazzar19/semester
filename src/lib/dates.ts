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

export function formatClock(totalSeconds: number): string {
  const safe = Math.max(0, Math.floor(totalSeconds));
  const minutes = Math.floor(safe / 60);
  const seconds = safe % 60;
  return `${String(minutes).padStart(2, "0")}:${String(seconds).padStart(2, "0")}`;
}

export function formatStudyDuration(totalSeconds: number): string {
  const safe = Math.max(0, Math.floor(totalSeconds));
  const hours = Math.floor(safe / 3600);
  const minutes = Math.floor((safe % 3600) / 60);
  if (hours > 0) return `${hours} h ${minutes} min`;
  if (minutes > 0) return `${minutes} min`;
  return `${safe} s`;
}

export function formatSessionStamp(stamp: string): string {
  return format(parseISO(stamp), "d. MMM HH:mm", { locale: srLatn });
}
