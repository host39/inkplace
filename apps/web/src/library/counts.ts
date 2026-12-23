import type { CountsDto, DocumentKindDto, SourceCheckDto } from "@inkspace/contracts";

const FIELDS = {
  document: "documents",
  spreadsheet: "spreadsheets",
  presentation: "presentations",
} as const satisfies Record<DocumentKindDto, keyof CountsDto>;

export type FileCount = {
  files: number;
  /** `false` when there are more, because a source is large or does not answer. */
  isComplete: boolean;
};

/** How many files the sources hold, of one kind or of all. Unknown until one of them answered. */
export function countFiles(
  checks: SourceCheckDto[],
  kind?: DocumentKindDto
): FileCount | undefined {
  const counted = checks.flatMap(({ counts }) => counts ?? []);
  if (counted.length === 0) {
    return undefined;
  }
  const fields = kind ? [FIELDS[kind]] : Object.values(FIELDS);
  return {
    files: counted.flatMap((counts) => fields.map((field) => counts[field])).reduce(add, 0),
    isComplete: counted.every((counts) => counts.isComplete),
  };
}

const add = (left: number, right: number) => left + right;
