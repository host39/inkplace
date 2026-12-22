import {
  type DocumentKindDto,
  type DocumentsDto,
  detailsResponseSchema,
  documentsSchema,
  type EntryDto,
  entrySchema,
  listResponseSchema,
  type PlaceDto,
  type SourceDto,
  sourceSchema,
} from "@inkspace/contracts";
import { apiBlob, apiFetch, apiSend } from "@web/api/client";
import API from "@web/api/endpoints";

/** The most documents the API returns at once. */
export const MAX_DOCUMENTS = 200;

export type DocumentsFilter = {
  source?: string;
  kind?: DocumentKindDto;
  query?: string;
  limit?: number;
};

const sourcesResponse = listResponseSchema(sourceSchema);
const entriesResponse = listResponseSchema(entrySchema);
const documentsResponse = detailsResponseSchema(documentsSchema);
const entryResponse = detailsResponseSchema(entrySchema);

function contentUrl({ sourceId, path }: PlaceDto): string {
  return `${API.content(sourceId)}?${new URLSearchParams({ path })}`;
}

export async function fetchSources(signal?: AbortSignal): Promise<SourceDto[]> {
  return (await apiFetch(API.sources, sourcesResponse, { signal })).items;
}

export async function fetchDocuments(
  filter: DocumentsFilter,
  signal?: AbortSignal
): Promise<DocumentsDto> {
  const query = new URLSearchParams({ limit: String(filter.limit ?? MAX_DOCUMENTS) });
  for (const name of ["source", "kind", "query"] as const) {
    const value = filter[name];
    if (value) {
      query.set(name, value);
    }
  }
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
