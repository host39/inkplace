import type { EntryDto } from "@inkspace/contracts";
import { expect, test } from "@rstest/core";
import { describeSmartFilter, isBetween, matches, toSmartFilter } from "@web/library/smartFilter";

const at = (...parts: [number, number, number, number?]) => new Date(...parts).toISOString();

test("a last day counts until its end, where the person is", () => {
  const filter = toSmartFilter({ words: "", changedFrom: "2026-11-01", changedTo: "2026-11-30" });
  expect(isBetween(at(2026, 10, 1), filter)).toBe(true);
  expect(isBetween(at(2026, 10, 30, 23), filter)).toBe(true);
  expect(isBetween(at(2026, 11, 1), filter)).toBe(false);
  expect(isBetween(at(2026, 9, 31, 23), filter)).toBe(false);
  expect(isBetween(undefined, filter)).toBe(false);
  expect(isBetween(undefined, toSmartFilter({ words: "solar" }))).toBe(true);
});

test("a folder is filtered by names", () => {
  const entry: EntryDto = {
    sourceId: "my-files",
    path: "Solar Readings 2026.xlsx",
    name: "Solar Readings 2026.xlsx",
    isFolder: false,
    size: 1,
    isReachable: true,
    canWrite: true,
  };
  expect(matches(entry, { words: "2026 solar" })).toBe(true);
  expect(matches(entry, { words: "solar panels" })).toBe(false);
});

test("says what the chips do not show", () => {
  expect(describeSmartFilter({ words: "", kind: "document" })).toBe("");
  const filter = toSmartFilter({ words: "solar", changedFrom: "2020-11-01" });
  expect(describeSmartFilter(filter)).toMatch(/^“solar”, Changed Since .*2020/);
});
