// A filter that the assistant made out of a sentence.

import type { DocumentKindDto, EntryDto, SmartFilterDto } from "@inkspace/contracts";
import { formatDate } from "@web/library/format";

export type Period = {
  /** Moments, as RFC 3339. The end is not part of it. */
  changedAfter?: string;
  changedBefore?: string;
};

export type SmartFilter = Period & {
  words: string;
  kind?: DocumentKindDto;
  sourceId?: string;
};

/** The start of a day where the person is. */
function startOf(day: string, daysLater = 0): string {
  const [year = 0, month = 1, date = 1] = day.split("-").map(Number);
  return new Date(year, month - 1, date + daysLater).toISOString();
}

export function toSmartFilter(filter: SmartFilterDto): SmartFilter {
  const { words, kind, sourceId, changedFrom, changedTo } = filter;
  return {
    words,
    kind,
    sourceId,
    changedAfter: changedFrom && startOf(changedFrom),
    changedBefore: changedTo && startOf(changedTo, 1),
  };
}

export function isBetween(iso: string | undefined, { changedAfter, changedBefore }: Period) {
  if (!changedAfter && !changedBefore) {
    return true;
  }
  const time = iso ? Date.parse(iso) : Number.NaN;
  return (
    (!changedAfter || time >= Date.parse(changedAfter)) &&
    (!changedBefore || time < Date.parse(changedBefore))
  );
}

/** For a folder, where only names are known. */
export function matches(entry: EntryDto, filter: SmartFilter): boolean {
  const name = entry.name.toLowerCase();
  const words = filter.words.toLowerCase().split(/\s+/).filter(Boolean);
  return words.every((word) => name.includes(word)) && isBetween(entry.modifiedAt, filter);
}

/** `“solar”, Changed Since 1 Nov`: what the chips of a list do not show already. */
export function describeSmartFilter({ words, changedAfter, changedBefore }: SmartFilter): string {
  const lastDay = changedBefore && new Date(Date.parse(changedBefore) - 1).toISOString();
  const parts = [
    words && `“${words}”`,
    changedAfter && lastDay && `Changed ${formatDate(changedAfter)} to ${formatDate(lastDay)}`,
    changedAfter && !lastDay && `Changed Since ${formatDate(changedAfter)}`,
    !changedAfter && lastDay && `Changed Until ${formatDate(lastDay)}`,
  ];
  return parts.filter(Boolean).join(", ");
}
