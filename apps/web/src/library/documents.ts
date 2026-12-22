// Files of every source, for the pages. My files of an encrypted account come from the browser
// itself, everything else from the API.

import type { DocumentsDto, EntryDto, PlaceDto } from "@inkspace/contracts";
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

export type { DocumentsFilter } from "@web/api/routes/documents";
export { MAX_DOCUMENTS } from "@web/api/routes/documents";

function isEncrypted(sourceId: string): boolean {
  return sourceId === MY_FILES && getVault().lock !== "off";
}

export async function fetchEntries(place: PlaceDto, signal?: AbortSignal): Promise<EntryDto[]> {
  return isEncrypted(place.sourceId)
    ? listFolder((await listFiles(signal)).files, place.path)
    : api.fetchEntries(place, signal);
}

export async function fetchDocuments(
  filter: api.DocumentsFilter,
  signal?: AbortSignal
): Promise<DocumentsDto> {
  const answer = api.fetchDocuments(filter, signal);
  if (!isEncrypted(MY_FILES)) {
    return answer;
  }
  const [{ documents, sources }, mine] = await Promise.all([answer, findOwn(filter, signal)]);
  const own = sources.some(({ source }) => source.id === MY_FILES) ? mine.documents : [];
  const others = documents.filter((entry) => entry.sourceId !== MY_FILES);
  return {
    documents: sortEntries([...own, ...others], "modified").slice(
      0,
      filter.limit ?? api.MAX_DOCUMENTS
    ),
    sources: sources.map((status) =>
      status.source.id === MY_FILES ? { source: status.source, ...mine.trouble } : status
    ),
  };
}

type Own = { documents: EntryDto[]; trouble?: { error: string; code?: string } };

/** The rest of the list works while My files are locked or do not answer. */
async function findOwn(filter: api.DocumentsFilter, signal?: AbortSignal): Promise<Own> {
  try {
    const query = filter.query?.toLowerCase() ?? "";
    const entries = (await listFiles(signal)).files.map(toEntry);
    const documents = entries.filter(
      ({ name, kind }) =>
        name.toLowerCase().includes(query) && (!filter.kind || kind === filter.kind)
    );
    return { documents };
  } catch (error) {
    const code = getVault().lock === "open" ? undefined : "LOCKED";
    return { documents: [], trouble: { error: describeError(error), code } };
  }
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
