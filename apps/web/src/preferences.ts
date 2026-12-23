// Choices about how the app looks and behaves on this device.

import { setRegion } from "@web/library/format";
import { useSyncExternalStore } from "react";
import { z } from "zod";

export const ACCENTS = ["indigo", "blue", "teal", "green", "orange", "rose", "graphite"] as const;

/** Where dates and times are written the way they are shown. `device` follows the browser. */
export const REGIONS = ["device", "en-AU", "en-CA", "en-GB", "en-IN", "en-US"] as const;

const preferencesSchema = z.object({
  theme: z.enum(["light", "dark", "system"]).catch("system"),
  accent: z.enum(ACCENTS).catch("indigo"),
  view: z.enum(["list", "grid"]).catch("list"),
  openIn: z.enum(["new-tab", "same-tab"]).catch("new-tab"),
  /** Keeps the files of a source that does not answer in the lists. */
  showsUnreachable: z.boolean().catch(true),
  region: z.enum(REGIONS).catch("device"),
});

export type Preferences = z.infer<typeof preferencesSchema>;

const KEY = "inkspace.preferences";
const listeners = new Set<() => void>();

function read(): Preferences {
  try {
    return preferencesSchema.parse(JSON.parse(localStorage.getItem(KEY) ?? "{}"));
  } catch {
    return preferencesSchema.parse({});
  }
}

let preferences = read();

/** Hands the theme and the accent to the style sheet, and the region to the dates. */
export function applyAppearance(): void {
  const { dataset } = document.documentElement;
  dataset.theme = preferences.theme;
  dataset.accent = preferences.accent;
  setRegion(preferences.region === "device" ? undefined : preferences.region);
}

function publish(next: Preferences): void {
  preferences = next;
  applyAppearance();
  for (const listener of listeners) {
    listener();
  }
}

export function changePreferences(change: Partial<Preferences>): void {
  const next = { ...preferences, ...change };
  localStorage.setItem(KEY, JSON.stringify(next));
  publish(next);
}

window.addEventListener("storage", (event) => {
  if (event.key === KEY) {
    publish(read());
  }
});

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

export function usePreferences(): Preferences {
  return useSyncExternalStore(subscribe, () => preferences);
}
