import {
  type DocumentKindDto,
  type DocumentsDto,
  detailsResponseSchema,
  documentsSchema,
  type EntryDto,
  entrySchema,
  listResponseSchema,
  type PlaceDto,
  type SearchResultsDto,
  type SourceCheckDto,
  type SourceDto,
  searchResultsSchema,
  sourceCheckSchema,
  sourceSchema,
} from "@inkspace/contracts";
import { apiBlob, apiFetch, apiSend } from "@web/api/client";
import API from "@web/api/endpoints";

/** The most documents the API returns at once. */
export const MAX_DOCUMENTS = 200;

export type DocumentsFilter = {
  source?: string;
  kind?: DocumentKindDto;
};

const sourcesResponse = listResponseSchema(sourceSchema);
const checksResponse = listResponseSchema(sourceCheckSchema);
const searchResponse = detailsResponseSchema(searchResultsSchema);
const entriesResponse = listResponseSchema(entrySchema);
const documentsResponse = detailsResponseSchema(documentsSchema);
const entryResponse = detailsResponseSchema(entrySchema);

function contentUrl({ sourceId, path }: PlaceDto): string {
  return `${API.content(sourceId)}?${new URLSearchParams({ path })}`;
}

export async function fetchSources(signal?: AbortSignal): Promise<SourceDto[]> {
  return (await apiFetch(API.sources, sourcesResponse, { signal })).items;
}

/** What is in every source and whether it answers. A new check asks the sources again. */
export async function fetchChecks(signal?: AbortSignal, isNew = false): Promise<SourceCheckDto[]> {
  const url = isNew ? `${API.checks}?refresh=true` : API.checks;
  return (await apiFetch(url, checksResponse, { signal })).items;
}

export type SearchFilter = {
  query: string;
  kind?: DocumentKindDto;
  source?: string;
  /** Moments, as RFC 3339. */
  changedAfter?: string;
  changedBefore?: string;
};

/** Files whose name or text has the words. */
export async function searchDocuments(
  filter: SearchFilter,
  signal?: AbortSignal
): Promise<SearchResultsDto> {
  const given = Object.entries(filter).filter(([, value]) => value);
  const query = new URLSearchParams(given);
  return (await apiFetch(`${API.search}?${query}`, searchResponse, { signal })).data;
}

export async function fetchDocuments(
  filter: DocumentsFilter,
  signal?: AbortSignal
): Promise<DocumentsDto> {
  const given = Object.entries({ ...filter, limit: String(MAX_DOCUMENTS) });
  const query = new URLSearchParams(given.filter(([, value]) => value));
  return (await apiFetch(`${API.documents}?${query}`, documentsResponse, { signal })).data;
}

export async function fetchEntries(
  { sourceId, path }: PlaceDto,
  signal?: AbortSignal
): Promise<EntryDto[]> {
  const query = new URLSearchParams({ path });
  return (await apiFetch(`${API.entries(sourceId)}?${query}`, entriesResponse, { signal })).items;
}

export function fetchContent(place: PlaceDto): Promise<Blob> {
  return apiBlob(contentUrl(place));
}

/** Stores a new document. An empty one is blank. Never replaces a file. */
export async function storeDocument(place: PlaceDto, content: Blob): Promise<EntryDto> {
  const options = { method: "PUT", body: content } as const;
  return (await apiFetch(contentUrl(place), entryResponse, options)).data;
}

export function deleteDocument(place: PlaceDto): Promise<void> {
  return apiSend(contentUrl(place), { method: "DELETE" });
}

export async function resolveLink(url: string): Promise<EntryDto> {
  return (await apiFetch(API.links, entryResponse, { method: "POST", body: { url } })).data;
}
