// Names and places of files, as people read them.

import type { DocumentKindDto, EntryDto, PlaceDto, SourceDto } from "@inkspace/contracts";

export const KINDS = [
  "document",
  "spreadsheet",
  "presentation",
] as const satisfies DocumentKindDto[];

type KindNames = {
  one: string;
  many: string;
  /** What a new file of this kind is saved as. */
  extension: string;
};

export const KIND_NAMES: Record<DocumentKindDto, KindNames> = {
  document: { one: "Document", many: "Documents", extension: "docx" },
  spreadsheet: { one: "Spreadsheet", many: "Spreadsheets", extension: "xlsx" },
  presentation: { one: "Presentation", many: "Presentations", extension: "pptx" },
};

/** The files the API takes (`DocumentKind` in `packages/core`). */
const EXTENSIONS: Record<DocumentKindDto, string[]> = {
  document: ["doc", "docm", "docx", "dot", "dotm", "dotx", "fodt", "odt", "ott", "rtf"],
  spreadsheet: [
    ...["csv", "fods", "ods", "ots"],
    ...["xls", "xlsb", "xlsm", "xlsx", "xlt", "xltm", "xltx"],
  ],
  presentation: [
    ...["fodp", "odp", "otp", "pot", "potm", "potx"],
    ...["pps", "ppsm", "ppsx", "ppt", "pptm", "pptx"],
  ],
};

export const ACCEPTED_FILES = KINDS.flatMap((kind) => EXTENSIONS[kind])
  .map((extension) => `.${extension}`)
  .join(",");

export function kindOf(name: string): DocumentKindDto | undefined {
  const extension = splitName(name).extension.toLowerCase();
  return KINDS.find((kind) => EXTENSIONS[kind].includes(extension));
}

/** `Plan.v2.docx` is `Plan.v2` and `docx`. */
export function splitName(name: string): { stem: string; extension: string } {
  const dot = name.lastIndexOf(".");
  return dot > 0
    ? { stem: name.slice(0, dot), extension: name.slice(dot + 1) }
    : { stem: name, extension: "" };
}

export function fileName(path: string): string {
  return path.slice(path.lastIndexOf("/") + 1);
}

/** The folder a file is in. Empty for the source itself. */
export function parentPath(path: string): string {
  return path.slice(0, Math.max(path.lastIndexOf("/"), 0));
}

export function joinPath(folder: string, name: string): string {
  return folder ? `${folder}/${name}` : name;
}

/** `Plan.docx`, or `Plan (2).docx` when there is one already. */
export function freePath(path: string, isTaken: (path: string) => boolean): string {
  const { stem, extension } = splitName(fileName(path));
  const ending = extension && `.${extension}`;
  let free = path;
  for (let count = 2; isTaken(free); count++) {
    free = joinPath(parentPath(path), `${stem} (${count})${ending}`);
  }
  return free;
}

/** `Nextcloud › Projects › Homelab` */
export function describePlace(sourceName: string, path: string): string {
  return [sourceName, ...path.split("/").filter(Boolean)].join(" › ");
}

/** Why a name cannot be used for a file, or `undefined` when it can. */
export function nameProblem(name: string): string | undefined {
  if (!name.trim()) {
    return "Enter a name.";
  }
  return name.includes("/") ? "A name cannot contain a slash." : undefined;
}

export function sameEntry(left: PlaceDto, right: PlaceDto): boolean {
  return left.sourceId === right.sourceId && left.path === right.path;
}

/** Whether a text is an address rather than something to search for. */
export function isLink(text: string): boolean {
  return /^https?:\/\/\S+$/i.test(text.trim()) && URL.canParse(text.trim());
}

export type SortOrder = "modified" | "name";

/** Folders first, then by the order. */
export function sortEntries(entries: readonly EntryDto[], order: SortOrder): EntryDto[] {
  const byName = (left: EntryDto, right: EntryDto) =>
    left.name.localeCompare(right.name, undefined, { numeric: true, sensitivity: "base" });
  return entries.toSorted((left, right) => {
    if (left.isFolder !== right.isFolder) {
      return left.isFolder ? -1 : 1;
    }
    if (order === "name" || left.isFolder) {
      return byName(left, right);
    }
    return (
      Date.parse(right.modifiedAt ?? "1970-01-01") - Date.parse(left.modifiedAt ?? "1970-01-01") ||
      byName(left, right)
    );
  });
}

/** The id of the source with the person's own files (`SourceId` in `packages/core`). */
export const MY_FILES = "my-files";

/** Whether Inkspace may delete files there. Other sources have a bin of their own. */
export function canDeleteFrom(source: SourceDto | undefined): boolean {
  return source?.kind === "my_files";
}

/** Whether a file can go there. The top of OxiCloud only holds drives. */
export function canSaveIn(source: SourceDto | undefined, folder: string): boolean {
  return !!source?.isWritable && (source.kind !== "oxicloud" || folder !== "");
}
