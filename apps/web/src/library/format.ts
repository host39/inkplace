const MINUTE = 60_000;
const DAY = 24 * 60 * MINUTE;

function startOfDay(date: Date): number {
  return new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime();
}

/** `12 min ago`, `Today, 9:14 AM`, `Yesterday, 6:40 PM`, `15 Dec` or `15 Dec 2025`. */
export function formatWhen(iso: string | undefined, now = new Date()): string {
  if (!iso) {
    return "Unknown";
  }
  const date = new Date(iso);
  const age = now.getTime() - date.getTime();
  if (age >= 0 && age < MINUTE) {
    return "Just now";
  }
  if (age >= 0 && age < 60 * MINUTE) {
    return `${Math.floor(age / MINUTE)} min ago`;
  }
  const time = date.toLocaleTimeString(undefined, { hour: "numeric", minute: "2-digit" });
  // Rounded, because a day with a clock change does not have 24 hours.
  const days = Math.round((startOfDay(now) - startOfDay(date)) / DAY);
  if (days === 0) {
    return `Today, ${time}`;
  }
  if (days === 1) {
    return `Yesterday, ${time}`;
  }
  return date.toLocaleDateString(undefined, {
    day: "numeric",
    month: "short",
    year: date.getFullYear() === now.getFullYear() ? undefined : "numeric",
  });
}

const UNITS = ["B", "KB", "MB", "GB"];

export function formatSize(bytes: number): string {
  const unit = Math.min(Math.floor(Math.log2(Math.max(bytes, 1)) / 10), UNITS.length - 1);
  const value = bytes / 1024 ** unit;
  return `${value.toLocaleString(undefined, { maximumFractionDigits: value < 10 ? 1 : 0 })} ${UNITS[unit]}`;
}
