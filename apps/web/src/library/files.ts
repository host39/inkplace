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
export const EXTENSIONS: Record<DocumentKindDto, string[]> = {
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

/** What people call the formats they meet most. */
const FORMATS: Record<string, string> = {
  docx: "Word Document",
  xlsx: "Excel Workbook",
  pptx: "PowerPoint Presentation",
  odt: "OpenDocument Text",
  ods: "OpenDocument Spreadsheet",
  odp: "OpenDocument Presentation",
  csv: "Comma-Separated Values",
  rtf: "Rich Text",
};

/** `Excel Workbook (.xlsx)` */
export function describeFormat(name: string): string {
  const extension = splitName(name).extension.toLowerCase();
  const kind = kindOf(name);
  return `${FORMATS[extension] ?? (kind && KIND_NAMES[kind].one) ?? "File"} (.${extension})`;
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

/** What the folders of the server are together. */
export const SERVER_PATHS = "Server Paths";

/** `Nextcloud › Projects › Homelab`. Folders of the server start with `Server Paths`. */
export function describePlace(source: SourceDto | undefined, path: string): string {
  const start = source?.kind === "folder" ? [SERVER_PATHS, source.name] : [sourceName(source)];
  return [...start, ...path.split("/").filter(Boolean)].join(" › ");
}

export function sourceName(source: SourceDto | undefined): string {
  return source?.name ?? "Disconnected Source";
}

/** Folders of the server last. Two accounts on one server share a name, so their owner tells them
 * apart. */
export function arrangeSources(sources: SourceDto[]): SourceDto[] {
  const isFolder = ({ kind }: SourceDto) => kind === "folder";
  const arranged = [...sources.filter((source) => !isFolder(source)), ...sources.filter(isFolder)];
  return arranged.map((source) => {
    const isShared = sources.some(({ id, name }) => id !== source.id && name === source.name);
    return isShared && source.account
      ? { ...source, name: `${source.name} (${source.account})` }
      : source;
  });
}

export type SourceGroup = { id: string; name: string; sources: SourceDto[] };

/** The sources as lists show them: folders of the server stand together. */
export function groupSources(sources: SourceDto[]): SourceGroup[] {
  const folders = sources.filter(({ kind }) => kind === "folder");
  const alone = sources
    .filter((source) => folders.length === 1 || source.kind !== "folder")
    .map((source) => ({ id: source.id, name: source.name, sources: [source] }));
  return folders.length > 1
    ? [...alone, { id: "server-paths", name: SERVER_PATHS, sources: folders }]
    : alone;
}

/** `cloud.example.org`. An address without encryption keeps its `http://`. */
export function withoutScheme(address: string): string {
  return address.replace(/^https:\/\//, "");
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

/** Tells files apart in lists. */
export function entryKey({ sourceId, path }: PlaceDto): string {
  return `${sourceId}/${path}`;
}

/** Whether a text is an address rather than something to search for. */
export function isLink(text: string): boolean {
  return /^https?:\/\/\S+$/i.test(text.trim()) && URL.canParse(text.trim());
}

export type SortOrder = "opened" | "modified" | "name";

/** What an order says about a file, for the column with dates. */
export function dateOf(entry: EntryDto, order: SortOrder): string | undefined {
  return order === "modified" ? entry.modifiedAt : entry.openedAt;
}

const time = (iso: string | undefined) => (iso ? Date.parse(iso) : 0);

/** Folders first, then by the order. Files that nobody opened come after the others, newest first. */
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
      time(dateOf(right, order)) - time(dateOf(left, order)) ||
      time(right.modifiedAt) - time(left.modifiedAt) ||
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
