// Files of every source, for the pages. Inkspace Storage of an encrypted account comes from the
// browser itself, everything else from the API.

import type {
  CountsDto,
  DocumentKindDto,
  DocumentsDto,
  EntryDto,
  PlaceDto,
  SearchHitDto,
  SearchResultsDto,
  SourceCheckDto,
  SourceStatusDto,
} from "@inkspace/contracts";
import { describeError } from "@web/api/client";
import * as api from "@web/api/routes/documents";
import {
  addFile,
  deleteFile,
  findFile,
  listFiles,
  listFolder,
  readFile,
  toEntry,
} from "@web/encryption/files";
import { getVault } from "@web/encryption/vault";
import { MY_FILES, sortEntries } from "@web/library/files";
import { isBetween } from "@web/library/smartFilter";

export { MAX_DOCUMENTS } from "@web/api/routes/documents";

export type DocumentsFilter = {
  kind?: DocumentKindDto;
  /** Every source without it. */
  sources?: string[];
};

export type SearchFilter = DocumentsFilter & {
  query: string;
  /** Moments, as RFC 3339. */
  changedAfter?: string;
  changedBefore?: string;
};

function isEncrypted(sourceId: string): boolean {
  return sourceId === MY_FILES && getVault().lock !== "off";
}

export async function fetchEntries(place: PlaceDto, signal?: AbortSignal): Promise<EntryDto[]> {
  return isEncrypted(place.sourceId)
    ? listFolder((await listFiles(signal)).files, place.path)
    : api.fetchEntries(place, signal);
}

/** The API takes one source or all of them. */
function askEach<T>(sources: string[] | undefined, ask: (source?: string) => Promise<T>) {
  return Promise.all(sources ? sources.map(ask) : [ask()]);
}

export async function fetchDocuments(
  { kind, sources }: DocumentsFilter,
  signal?: AbortSignal
): Promise<DocumentsDto> {
  const answers = await askEach(sources, (source) => api.fetchDocuments({ kind, source }, signal));
  const documents = answers.flatMap((answer) => answer.documents);
  const statuses = answers.flatMap((answer) => answer.sources);
  const mine = await findOwn(statuses, signal);
  if (!mine) {
    return { documents, sources: statuses };
  }
  const own = mine.documents.filter((entry) => !kind || entry.kind === kind);
  return {
    documents: sortEntries([...own, ...withoutOwn(documents)], "opened").slice(
      0,
      api.MAX_DOCUMENTS
    ),
    sources: withTrouble(statuses, mine.trouble),
  };
}

/** Encrypted files are found by their names, because nobody else can read what they say. */
export async function searchDocuments(
  { sources, ...filter }: SearchFilter,
  signal?: AbortSignal
): Promise<SearchResultsDto> {
  const answers = await askEach(sources, (source) =>
    api.searchDocuments({ ...filter, source }, signal)
  );
  const hits = answers.flatMap((answer) => answer.hits);
  const statuses = answers.flatMap((answer) => answer.sources);
  const isComplete = answers.every((answer) => answer.isComplete);
  const mine = await findOwn(statuses, signal);
  if (!mine) {
    return { hits, sources: statuses, isComplete };
  }
  const words = filter.query.toLowerCase();
  const own: SearchHitDto[] = mine.documents
    .filter(
      (entry) =>
        entry.name.toLowerCase().includes(words) &&
        (!filter.kind || entry.kind === filter.kind) &&
        isBetween(entry.modifiedAt, filter)
    )
    .map((entry) => ({ entry }));
  return {
    hits: [...own, ...hits.filter(({ entry }) => entry.sourceId !== MY_FILES)],
    sources: withTrouble(statuses, mine.trouble),
    isComplete,
  };
}

type Own = { documents: EntryDto[]; trouble?: { error: string; code?: string } };

function withoutOwn(documents: EntryDto[]): EntryDto[] {
  return documents.filter((entry) => entry.sourceId !== MY_FILES);
}

function withTrouble(statuses: SourceStatusDto[], trouble: Own["trouble"]): SourceStatusDto[] {
  return statuses.map((status) =>
    status.source.id === MY_FILES ? { source: status.source, ...trouble } : status
  );
}

/**
 * The person's own files, when they are encrypted and asked for. The rest of the list works while
 * they are locked or do not answer.
 */
async function findOwn(statuses: SourceStatusDto[], signal?: AbortSignal) {
  if (!isEncrypted(MY_FILES) || !statuses.some(({ source }) => source.id === MY_FILES)) {
    return undefined;
  }
  return listOwn(signal);
}

async function listOwn(signal?: AbortSignal): Promise<Own> {
  try {
    return { documents: (await listFiles(signal)).files.map(toEntry) };
  } catch (error) {
    const code = getVault().lock === "open" ? undefined : "LOCKED";
    return { documents: [], trouble: { error: describeError(error), code } };
  }
}

function countKinds(entries: EntryDto[]): CountsDto {
  const count = (kind: DocumentKindDto) => entries.filter((entry) => entry.kind === kind).length;
  return {
    documents: count("document"),
    spreadsheets: count("spreadsheet"),
    presentations: count("presentation"),
    isComplete: true,
  };
}

/** What is in every source and whether it answers. */
export async function fetchChecks(signal?: AbortSignal, isNew = false): Promise<SourceCheckDto[]> {
  const checks = await api.fetchChecks(signal, isNew);
  if (!isEncrypted(MY_FILES)) {
    return checks;
  }
  const { documents, trouble } = await listOwn(signal);
  const counts = trouble ? undefined : countKinds(documents);
  const checkedAt = new Date().toISOString();
  return checks.map((check) =>
    check.sourceId === MY_FILES ? { sourceId: MY_FILES, checkedAt, counts, ...trouble } : check
  );
}

export async function fetchContent(place: PlaceDto): Promise<Blob> {
  return isEncrypted(place.sourceId)
    ? readFile(await findFile(place.path))
    : api.fetchContent(place);
}

/** Stores a new document. An empty one is blank. Never replaces a file. */
export async function storeDocument(place: PlaceDto, content: Blob): Promise<EntryDto> {
  return isEncrypted(place.sourceId)
    ? toEntry(await addFile(place.path, content))
    : api.storeDocument(place, content);
}

export async function deleteDocument(place: PlaceDto): Promise<void> {
  return isEncrypted(place.sourceId)
    ? deleteFile(await findFile(place.path))
    : api.deleteDocument(place);
}
