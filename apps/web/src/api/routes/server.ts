import {
  type CertificateDto,
  certificateSchema,
  detailsResponseSchema,
  type EditorStatusDto,
  editorStatusSchema,
  listResponseSchema,
} from "@inkspace/contracts";
import { apiFetch } from "@web/api/client";
import API from "@web/api/endpoints";

const editorResponse = detailsResponseSchema(editorStatusSchema);
const certificatesResponse = listResponseSchema(certificateSchema);

export async function fetchEditorStatus(signal?: AbortSignal): Promise<EditorStatusDto> {
  return (await apiFetch(API.editor, editorResponse, { signal })).data;
}

/** Only administrators may ask. */
export async function fetchCertificates(signal?: AbortSignal): Promise<CertificateDto[]> {
  return (await apiFetch(API.certificates, certificatesResponse, { signal })).items;
}
