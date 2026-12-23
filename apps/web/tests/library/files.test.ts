import type { EntryDto, SourceDto } from "@inkspace/contracts";
import { describe, expect, test } from "@rstest/core";
import {
  arrangeSources,
  canSaveIn,
  describeFormat,
  describePlace,
  groupSources,
  isLink,
  joinPath,
  nameProblem,
  parentPath,
  type SortOrder,
  sortEntries,
  splitName,
} from "@web/library/files";

function entry(name: string, change: Partial<EntryDto> = {}): EntryDto {
  return {
    sourceId: "my-files",
    path: name,
    name,
    kind: "document",
    isFolder: false,
    size: 1,
    isReachable: true,
    canWrite: true,
    ...change,
  };
}

function source(kind: SourceDto["kind"], isWritable = true): SourceDto {
  return { id: kind, name: kind, kind, isWritable };
}

describe("names and places", () => {
  test("splits a name at its last dot", () => {
    expect(splitName("Plan.v2.docx")).toEqual({ stem: "Plan.v2", extension: "docx" });
    expect(splitName("README")).toEqual({ stem: "README", extension: "" });
    expect(splitName(".docx")).toEqual({ stem: ".docx", extension: "" });
  });

  test("takes paths apart and puts them together", () => {
    expect(parentPath("Projects/Homelab/Plan.docx")).toBe("Projects/Homelab");
    expect(parentPath("Plan.docx")).toBe("");
    expect(joinPath("", "Plan.docx")).toBe("Plan.docx");
    expect(joinPath("Projects", "Plan.docx")).toBe("Projects/Plan.docx");
    expect(describePlace(source("nextcloud"), "Projects/Homelab")).toBe(
      "nextcloud › Projects › Homelab"
    );
    expect(describePlace(source("folder"), "docs")).toBe("Server Paths › folder › docs");
  });

  test("refuses names that would end up somewhere else", () => {
    expect(nameProblem("  ")).toBeDefined();
    expect(nameProblem("a/b")).toBeDefined();
    expect(nameProblem("Spare Parts")).toBeUndefined();
  });
});

test("tells links from words to search for", () => {
  expect(isLink(" https://cloud.example.com/f/12 ")).toBe(true);
  expect(isLink("http://cloud.example.com/f/12 plan")).toBe(false);
  expect(isLink("https://")).toBe(false);
  expect(isLink("http plan")).toBe(false);
});

test("sorts folders first, then by date or by name", () => {
  const entries = [
    entry("Old 10.docx", { modifiedAt: "2026-01-01T00:00:00Z" }),
    entry("Reports", { isFolder: true, kind: undefined, modifiedAt: "2020-01-01T00:00:00Z" }),
    entry("Old 9.docx", { modifiedAt: "2026-01-01T01:00:00+02:00" }),
    entry("undated.docx"),
    entry("New.docx", { modifiedAt: "2026-02-01T00:00:00Z" }),
  ];
  const names = (order: SortOrder) => sortEntries(entries, order).map(({ name }) => name);
  expect(names("modified")).toEqual([
    "Reports",
    "New.docx",
    "Old 10.docx",
    "Old 9.docx",
    "undated.docx",
  ]);
  expect(names("name")).toEqual([
    "Reports",
    "New.docx",
    "Old 9.docx",
    "Old 10.docx",
    "undated.docx",
  ]);
});

test("knows where files can go", () => {
  expect(canSaveIn(source("nextcloud"), "")).toBe(true);
  expect(canSaveIn(source("folder", false), "Reports")).toBe(false);
  expect(canSaveIn(source("oxicloud"), "")).toBe(false);
  expect(canSaveIn(source("oxicloud"), "Personal")).toBe(true);
  expect(canSaveIn(undefined, "")).toBe(false);
});

test("puts what was opened last on top, then the newest", () => {
  const entries = [
    entry("Old.docx", { modifiedAt: "2026-01-01T00:00:00Z" }),
    entry("New.docx", { modifiedAt: "2026-02-01T00:00:00Z" }),
    entry("Opened.docx", {
      modifiedAt: "2025-01-01T00:00:00Z",
      openedAt: "2025-06-01T00:00:00Z",
    }),
  ];
  const names = sortEntries(entries, "opened").map(({ name }) => name);
  expect(names).toEqual(["Opened.docx", "New.docx", "Old.docx"]);
});

test("names a format the way people know it", () => {
  expect(describeFormat("Costs.XLSX")).toBe("Excel Workbook (.xlsx)");
  expect(describeFormat("Talk.pps")).toBe("Presentation (.pps)");
});

describe("sources", () => {
  const named = (id: string, change: Partial<SourceDto>): SourceDto => ({
    ...source("nextcloud"),
    id,
    name: id,
    ...change,
  });

  test("two accounts on one server show whose they are", () => {
    const sources = [
      named("1", { name: "Cloud", account: "ann" }),
      named("2", { name: "Cloud", account: "bob" }),
      named("3", { name: "Other", account: "ann" }),
    ];
    expect(arrangeSources(sources).map(({ name }) => name)).toEqual([
      "Cloud (ann)",
      "Cloud (bob)",
      "Other",
    ]);
  });

  test("folders of the server stand together once there are two", () => {
    const one = [named("Family", { kind: "folder" }), named("Cloud", {})];
    expect(groupSources(one).map(({ name }) => name)).toEqual(["Family", "Cloud"]);
    const two = [...one, named("Archive", { kind: "folder" })];
    expect(groupSources(two).map(({ name }) => name)).toEqual(["Cloud", "Server Paths"]);
    expect(groupSources(two)[1]?.sources).toHaveLength(2);
  });
});
