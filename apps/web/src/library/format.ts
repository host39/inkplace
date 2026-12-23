const MINUTE = 60_000;
const DAY = 24 * 60 * MINUTE;

let region: string | undefined;

/** Dates and times follow this region, or the browser without one. */
export function setRegion(next: string | undefined): void {
  region = next;
}

function startOfDay(date: Date): number {
  return new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime();
}

/** Rounded, because a day with a clock change does not have 24 hours. */
function daysBetween(date: Date, now: Date): number {
  return Math.round((startOfDay(now) - startOfDay(date)) / DAY);
}

/** `9:14 AM` */
export function formatTime(iso: string): string {
  return new Date(iso).toLocaleTimeString(region, { hour: "numeric", minute: "2-digit" });
}

/** `15 Dec`, or `15 Dec 2025` in another year. */
export function formatDate(iso: string, now = new Date()): string {
  const date = new Date(iso);
  return date.toLocaleDateString(region, {
    day: "numeric",
    month: "short",
    year: date.getFullYear() === now.getFullYear() ? undefined : "numeric",
  });
}

/** `Just Now` or `12 Min Ago` in the last hour. */
function formatRecent(iso: string, now: Date): string | undefined {
  const age = now.getTime() - Date.parse(iso);
  if (age < 0 || age >= 60 * MINUTE) {
    return undefined;
  }
  return age < MINUTE ? "Just Now" : `${Math.floor(age / MINUTE)} Min Ago`;
}

/** `Today`, `Yesterday` or a date, where there is little room. */
export function formatDay(iso: string, now = new Date()): string {
  const days = daysBetween(new Date(iso), now);
  return days === 0 ? "Today" : days === 1 ? "Yesterday" : formatDate(iso, now);
}

/** `12 Min Ago`, `Today, 9:14 AM`, `Yesterday, 6:40 PM`, `15 Dec` or `15 Dec 2025`. */
export function formatWhen(iso: string, now = new Date()): string {
  const days = daysBetween(new Date(iso), now);
  const day = formatDay(iso, now);
  return formatRecent(iso, now) ?? (days === 0 || days === 1 ? `${day}, ${formatTime(iso)}` : day);
}

/** Like `formatWhen`, without the time of day. */
export function formatWhenShort(iso: string, now = new Date()): string {
  return formatRecent(iso, now) ?? formatDay(iso, now);
}

export function formatCount(count: number): string {
  return count.toLocaleString(region);
}

const UNITS = ["B", "KB", "MB", "GB"];

export function formatSize(bytes: number): string {
  const unit = Math.min(Math.floor(Math.log2(Math.max(bytes, 1)) / 10), UNITS.length - 1);
  const value = bytes / 1024 ** unit;
  return `${value.toLocaleString(region, { maximumFractionDigits: value < 10 ? 1 : 0 })} ${UNITS[unit]}`;
}
