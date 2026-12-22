import { expect, test } from "@rstest/core";
import { formatSize, formatWhen } from "@web/library/format";

const now = new Date(2026, 11, 22, 12, 0, 0);
const at = (...parts: [number, number, number, number, number]) =>
  formatWhen(new Date(...parts).toISOString(), now);

test("says when in the words people use", () => {
  expect(at(2026, 11, 22, 12, 0)).toBe("Just now");
  expect(at(2026, 11, 22, 11, 48)).toBe("12 min ago");
  expect(at(2026, 11, 22, 9, 14)).toMatch(/^Today, /);
  expect(at(2026, 11, 21, 23, 59)).toMatch(/^Yesterday, /);
  expect(at(2026, 11, 15, 8, 0)).not.toContain("2026");
  expect(at(2025, 11, 15, 8, 0)).toContain("2025");
  expect(formatWhen(undefined, now)).toBe("Unknown");
});

test("shows sizes with a fitting unit", () => {
  expect(formatSize(0)).toBe("0 B");
  expect(formatSize(1536)).toMatch(/^1.5 KB$/);
  expect(formatSize(48 * 1024)).toBe("48 KB");
  expect(formatSize(5 * 1024 ** 4)).toMatch(/GB$/);
});
