import { expect, test } from "@rstest/core";
import { countFiles } from "@web/library/counts";

const check = (documents: number, spreadsheets: number, isComplete = true) => ({
  sourceId: `${documents}`,
  checkedAt: "2026-12-23T00:00:00Z",
  counts: { documents, spreadsheets, presentations: 0, isComplete },
});

test("adds up what is known", () => {
  const down = { sourceId: "down", checkedAt: "2026-12-23T00:00:00Z", error: "No." };
  expect(countFiles([check(2, 3), check(4, 0), down])).toEqual({ files: 9, isComplete: true });
  expect(countFiles([check(2, 3), check(4, 0, false)], "document")).toEqual({
    files: 6,
    isComplete: false,
  });
  expect(countFiles([down])).toBeUndefined();
});
