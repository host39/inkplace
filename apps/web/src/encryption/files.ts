// Inkspace Storage of an encrypted account. The server only holds sealed records and sealed content, so
// names, folders, sizes and searches exist in the browser alone.

import type { EncryptedFileDto, EntryDto } from "@inkspace/contracts";
import type { Vault } from "@wasm/vault";
import { hasCode, refusal } from "@web/api/client";
import {
  deleteEncryptedFile,
  fetchEncryptedContent,
  fetchEncryptedFiles,
  saveEncryptedFile,
  sendEncryptedContent,
} from "@web/api/routes/encryption";
import { blankDocument } from "@web/encryption/blank";
import { attempt, loadModule, openContent, sealContent } from "@web/encryption/module";
import { readOpened } from "@web/encryption/opened";
import { checkVault, requireKey } from "@web/encryption/vault";
import { fileName, freePath, kindOf, MY_FILES, parentPath } from "@web/library/files";
import { log } from "@web/logging";
import { z } from "zod";

const recordSchema = z.object({
  path: z.string(),
  /** Names the content that belongs to this record. */
  version: z.string(),
  size: z.number(),
  modifiedAt: z.string(),
});

export type OwnFile = z.infer<typeof recordSchema> & { id: string; revision: number };

export type OwnFiles = {
  files: OwnFile[];
  /** Files that do not open with the key of the account. */
  unreadable: number;
};

type NewVersion = {
  path: string;
  content: Blob;
  modifiedAt?: string;
  /** The file that this is the next version of. */
  before?: OwnFile;
  /** The plain file that this one was made from. */
  replaces?: string;
};

const MAX_NAME_BYTES = 255;

function openRecord(key: Vault, { id, revision, kid, sealed }: EncryptedFileDto) {
  try {
    const record = attempt(() => key.openRecord(id, JSON.stringify({ kid, sealed })));
    return { ...recordSchema.parse(JSON.parse(record)), id, revision };
  } catch (error) {
    log("warn", "web.encryption.record.failed", { id, reason: String(error) });
    return undefined;
  }
}

/** Two devices can give two files the same name at the same moment. Then one gets a number. */
function giveNames(files: OwnFile[]): OwnFile[] {
  const taken = new Set<string>();
  return files
    .toSorted((left, right) => left.id.localeCompare(right.id))
    .map((file) => {
      const path = freePath(file.path, (candidate) => taken.has(candidate));
      taken.add(path);
      return { ...file, path };
    });
}

export async function listFiles(signal?: AbortSignal): Promise<OwnFiles> {
  const sealed = await fetchEncryptedFiles(signal);
  const key = requireKey();
  const files = sealed.flatMap((file) => openRecord(key, file) ?? []);
  return { files: giveNames(files), unreadable: sealed.length - files.length };
}

export async function findFile(path: string): Promise<OwnFile> {
  const { files } = await listFiles();
  const file = files.find((candidate) => candidate.path === path);
  if (!file) {
    throw refusal("This file is no longer in Inkspace Storage.", "ENTITY_NOT_FOUND");
  }
  return file;
}

export function toEntry({ id, path, size, modifiedAt }: OwnFile): EntryDto {
  const name = fileName(path);
  return {
    sourceId: MY_FILES,
    path,
    name,
    kind: kindOf(name),
    isFolder: false,
    size,
    modifiedAt,
    openedAt: readOpened()[id],
    isReachable: true,
    canWrite: true,
  };
}

/** What is directly in a folder. A folder exists for as long as there is a file in it. */
export function listFolder(files: OwnFile[], folder: string): EntryDto[] {
  const start = folder && `${folder}/`;
  const folders = new Map<string, EntryDto>();
  const entries: EntryDto[] = [];
  for (const file of files) {
    if (!file.path.startsWith(start)) {
      continue;
    }
    if (parentPath(file.path) === folder) {
      entries.push(toEntry(file));
      continue;
    }
    const [name = ""] = file.path.slice(start.length).split("/", 1);
    const path = `${start}${name}`;
    const about = { isFolder: true, size: 0, isReachable: true, canWrite: true };
    folders.set(path, { sourceId: MY_FILES, path, name, ...about });
  }
  return [...folders.values(), ...entries];
}

export async function readFile(file: OwnFile): Promise<Blob> {
  const sealed = await fetchEncryptedContent(file.id, file.revision);
  return openContent(requireKey(), file.id, file.version, sealed);
}

/** Refuses names that the file could not keep once encryption is turned off. */
function checkPath(path: string): void {
  const isName = (name: string) =>
    name !== "" &&
    name !== "." &&
    name !== ".." &&
    !name.includes("\0") &&
    !name.startsWith(".inkspace-part-") &&
    new TextEncoder().encode(name).length <= MAX_NAME_BYTES;
  if (!path.split("/").every(isName)) {
    throw refusal("This name cannot be used for a file.", "VALIDATION_ERROR");
  }
  if (!kindOf(fileName(path))) {
    throw refusal("Inkspace does not open files of this type.", "UNSUPPORTED_DOCUMENT");
  }
}

/** Stores a new file or the next version of one. Until it succeeds, the earlier version stays. */
export async function saveFile(next: NewVersion): Promise<OwnFile> {
  const { path, before, replaces } = next;
  checkPath(path);
  const { newId } = await loadModule();
  const content = next.content.size > 0 ? next.content : await blankDocument(path);
  const key = requireKey();
  const id = before?.id ?? newId();
  const version = newId();
  const sealed = await sealContent(key, id, version, content);
  const contentId = await sendEncryptedContent(sealed);
  const modifiedAt = next.modifiedAt ?? new Date().toISOString();
  const record = { path, version, size: content.size, modifiedAt };
  const envelope = attempt(() => requireKey().sealRecord(id, JSON.stringify(record)));
  try {
    const body = { ...JSON.parse(envelope), contentId, revision: before?.revision, replaces };
    const { revision } = await saveEncryptedFile(id, body);
    return { ...record, id, revision };
  } catch (error) {
    // The answer can get lost although the server has the file.
    const saved = await findVersion(version);
    if (saved) {
      return saved;
    }
    if (hasCode(error, "ENCRYPTION_OFF") || hasCode(error, "ENCRYPTION_KEY_REPLACED")) {
      await checkVault();
    }
    throw error;
  }
}

async function findVersion(version: string): Promise<OwnFile | undefined> {
  try {
    return (await listFiles()).files.find((file) => file.version === version);
  } catch {
    return undefined;
  }
}

/** Stores a new file. Never replaces one. */
export async function addFile(path: string, content: Blob): Promise<OwnFile> {
  const { files } = await listFiles();
  if (files.some((file) => file.path === path)) {
    throw refusal("There is already a file with this name.", "ENTRY_EXISTS");
  }
  return saveFile({ path, content });
}

export function deleteFile({ id, revision }: OwnFile): Promise<void> {
  return deleteEncryptedFile(id, revision);
}

export async function sameContent(left: Blob, right: Blob): Promise<boolean> {
  if (left.size !== right.size) {
    return false;
  }
  const [one, other] = await Promise.all([left.arrayBuffer(), right.arrayBuffer()]);
  const bytes = new Uint8Array(other);
  return new Uint8Array(one).every((byte, index) => byte === bytes[index]);
}
