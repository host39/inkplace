import {
  detailsResponseSchema,
  type EncryptedFileDto,
  type EncryptionDto,
  encryptedContentSchema,
  encryptedFileSchema,
  encryptionSchema,
  entrySchema,
  listResponseSchema,
  type SaveEncryptedFileRequest,
} from "@inkspace/contracts";
import {
  authRoutes,
  type VaultResponse,
  type VaultRetiredKeyResponse,
  vaultBodySchema,
  vaultNextBodySchema,
  vaultRetiredListBodySchema,
} from "@rsauth/contracts";
import { ApiError, apiBlob, apiFetch, apiSend } from "@web/api/client";
import API from "@web/api/endpoints";

const encryptionResponse = detailsResponseSchema(encryptionSchema);
const filesResponse = listResponseSchema(encryptedFileSchema);
const fileResponse = detailsResponseSchema(encryptedFileSchema);
const contentResponse = detailsResponseSchema(encryptedContentSchema);
const entryResponse = detailsResponseSchema(entrySchema);

export async function fetchEncryption(): Promise<EncryptionDto> {
  return (await apiFetch(API.encryption, encryptionResponse)).data;
}

/** The encrypted key of the account. `undefined` while the account is not encrypted. */
export async function fetchVault(): Promise<VaultResponse | undefined> {
  try {
    const path = API.accounts(authRoutes.vault);
    return (await apiFetch(path, vaultBodySchema, { expects: 404 })).data;
  } catch (error) {
    if (error instanceof ApiError && error.status === 404) {
      return undefined;
    }
    throw error;
  }
}

export async function fetchNextEpoch(): Promise<number> {
  return (await apiFetch(API.accounts(authRoutes.vaultNext), vaultNextBodySchema)).data.epoch;
}

/** The keys before the current one. */
export async function fetchRetiredKeys(): Promise<VaultRetiredKeyResponse[]> {
  const path = API.accounts(authRoutes.vaultRetired);
  return (await apiFetch(path, vaultRetiredListBodySchema)).items;
}

/** `token` is of a session that started a moment ago. */
export function createVault(body: unknown, token: string): Promise<void> {
  return apiSend(API.accounts(authRoutes.vault), { method: "POST", body, token });
}

export function changeVault(body: unknown): Promise<void> {
  return apiSend(API.accounts(authRoutes.vault), { method: "PATCH", body });
}

/** Fails when the server would refuse {@link deleteVault}. */
export function checkDeleteVault(): Promise<void> {
  return apiSend(API.accounts(authRoutes.disableVault), {});
}

export function deleteVault(body: unknown): Promise<void> {
  return apiSend(API.accounts(authRoutes.disableVault), { method: "POST", body });
}

export async function fetchEncryptedFiles(signal?: AbortSignal): Promise<EncryptedFileDto[]> {
  return (await apiFetch(API.encryptedFiles, filesResponse, { signal })).items;
}

export async function sendEncryptedContent(content: Blob): Promise<string> {
  const options = { method: "POST", body: content } as const;
  return (await apiFetch(API.encryptedContent, contentResponse, options)).data.contentId;
}

export async function saveEncryptedFile(
  id: string,
  body: SaveEncryptedFileRequest
): Promise<EncryptedFileDto> {
  const options = { method: "PUT", body } as const;
  return (await apiFetch(API.encryptedFile(id), fileResponse, options)).data;
}

export function fetchEncryptedContent(id: string, revision: number): Promise<Blob> {
  return apiBlob(`${API.encryptedFileContent(id)}?revision=${revision}`);
}

export function deleteEncryptedFile(id: string, revision: number): Promise<void> {
  return apiSend(`${API.encryptedFile(id)}?revision=${revision}`, { method: "DELETE" });
}

/** Turns an encrypted file into a plain one at `path`. */
export async function restoreFile(
  id: string,
  revision: number,
  path: string,
  content: Blob
): Promise<void> {
  const query = new URLSearchParams({ revision: String(revision), path });
  const options = { method: "POST", body: content } as const;
  await apiFetch(`${API.restoredFile(id)}?${query}`, entryResponse, options);
}
