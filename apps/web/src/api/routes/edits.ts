import {
  type ConflictChoiceDto,
  detailsResponseSchema,
  type EditDto,
  editSchema,
  listResponseSchema,
  type OpenEditDto,
  openEditSchema,
  type PlaceDto,
} from "@inkspace/contracts";
import { apiFetch } from "@web/api/client";
import API from "@web/api/endpoints";

const editsResponse = listResponseSchema(editSchema);
const editResponse = detailsResponseSchema(editSchema);
const openEditResponse = detailsResponseSchema(openEditSchema);

export async function openEdit(place: PlaceDto, signal: AbortSignal): Promise<OpenEditDto> {
  const options = { method: "POST", body: place, signal } as const;
  return (await apiFetch(API.edits, openEditResponse, options)).data;
}

/** Documents with changes that wait, or that went to a copy in the last week. */
export async function fetchUnsaved(signal?: AbortSignal): Promise<EditDto[]> {
  return (await apiFetch(API.edits, editsResponse, { signal })).items;
}

export async function fetchEdit(id: string, signal?: AbortSignal): Promise<EditDto> {
  return (await apiFetch(API.edit(id), editResponse, { signal })).data;
}

export async function resolveEdit(id: string, choice: ConflictChoiceDto): Promise<EditDto> {
  const options = { method: "POST", body: { choice } } as const;
  return (await apiFetch(API.resolveEdit(id), editResponse, options)).data;
}
