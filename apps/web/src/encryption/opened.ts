// When people opened their encrypted files. The server must not learn it, so this stays on the
// device, by the random id of the file and without its name.

import { z } from "zod";

const KEY = "inkspace.opened";
const MAX_FILES = 500;

const openedSchema = z.record(z.string(), z.string()).catch({});

export function readOpened(): Record<string, string> {
  try {
    return openedSchema.parse(JSON.parse(localStorage.getItem(KEY) ?? "{}"));
  } catch {
    return {};
  }
}

export function noteOpened(id: string): void {
  const { [id]: _, ...others } = readOpened();
  const latest = Object.entries(others)
    .toSorted(([, left], [, right]) => right.localeCompare(left))
    .slice(0, MAX_FILES - 1);
  const next = { ...Object.fromEntries(latest), [id]: new Date().toISOString() };
  localStorage.setItem(KEY, JSON.stringify(next));
}
