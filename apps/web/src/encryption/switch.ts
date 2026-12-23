// Moves Inkspace Storage between plain and encrypted. Every file moves on its own and is never in neither
// form, so an interruption leaves some files to move and the next try goes on with them.

import type { EntryDto } from "@inkspace/contracts";
import { hasCode, refusal } from "@web/api/client";
import { deleteDocument, fetchContent, fetchDocuments } from "@web/api/routes/documents";
import { deleteVault, fetchVault, restoreFile } from "@web/api/routes/encryption";
import {
  deleteFile,
  listFiles,
  type OwnFile,
  readFile,
  sameContent,
  saveFile,
} from "@web/encryption/files";
import { attempt } from "@web/encryption/module";
import {
  checkEverywhere,
  getVault,
  isSettled,
  noteArrived,
  noteSettled,
  requireKey,
  setWaiting,
} from "@web/encryption/vault";
import { freePath, MY_FILES } from "@web/library/files";

/** Another device can add files while encryption is turned off here. */
const MAX_ROUNDS = 5;

type OnProgress = (left: number) => void;

/** One tab at a time, or two would encrypt the same file twice. */
function alone<T>(task: () => Promise<T>): Promise<T> {
  return navigator.locks.request("inkspace.encryption", task);
}

async function listPlain(): Promise<EntryDto[]> {
  return (await fetchDocuments({ source: MY_FILES })).documents;
}

/** Encrypts every plain file in Inkspace Storage and answers whether there was one. */
export function encryptPlainFiles(onProgress?: OnProgress): Promise<boolean> {
  return alone(async () => {
    const waiting = new Set<string>();
    let moved = false;
    while (getVault().lock === "open") {
      const plain = (await listPlain()).filter((entry) => !waiting.has(entry.path));
      if (plain.length === 0) {
        break;
      }
      const { files } = await listFiles();
      for (const [index, entry] of plain.entries()) {
        onProgress?.(plain.length - index);
        if (await encrypt(entry, files)) {
          moved = true;
        } else {
          waiting.add(entry.path);
        }
      }
    }
    setWaiting([...waiting]);
    if (waiting.size === 0 && getVault().lock === "open") {
      noteSettled(true);
    }
    return moved;
  });
}

async function encrypt(entry: EntryDto, files: OwnFile[]): Promise<boolean> {
  try {
    const content = await fetchContent(entry);
    // Leftovers of an interrupted try exist only until everything is encrypted. Later, comparing
    // would tell a server that makes up a file whether there is one like it.
    const isLate = isSettled();
    const same = !isLate && files.find((file) => file.path === entry.path);
    if (same && (await sameContent(await readFile(same), content))) {
      await deleteDocument(entry);
      return true;
    }
    const path = freePath(entry.path, (taken) => files.some((file) => file.path === taken));
    const { modifiedAt } = entry;
    files.push(await saveFile({ path, content, modifiedAt, replaces: entry.path }));
    if (isLate) {
      noteArrived(path);
    }
    return true;
  } catch (error) {
    if (hasCode(error, "DOCUMENT_IN_USE")) {
      return false;
    }
    if (hasCode(error, "ENTITY_NOT_FOUND")) {
      // Another device encrypted it first.
      return true;
    }
    throw error;
  }
}

/** Turns every encrypted file into a plain one, and then encryption off. */
export function turnOffEncryption(onProgress?: OnProgress): Promise<void> {
  return alone(async () => {
    // An interruption leaves files in both forms again.
    noteSettled(false);
    for (let round = 0; round < MAX_ROUNDS; round++) {
      const { files, unreadable } = await listFiles();
      if (unreadable > 0) {
        throw refusal(
          "Some files do not open with your key, and turning encryption off would lose them.",
          "UNREADABLE_FILES"
        );
      }
      if (files.length === 0) {
        await removeVault();
        return;
      }
      for (const [index, file] of files.entries()) {
        onProgress?.(files.length - index);
        await decrypt(file);
      }
    }
    throw refusal("Another device keeps adding files. Close Inkspace there first.", "STILL_USED");
  });
}

async function decrypt(file: OwnFile): Promise<void> {
  const content = await readFile(file);
  const taken = new Set<string>();
  while (true) {
    const path = freePath(file.path, (candidate) => taken.has(candidate));
    try {
      await restoreFile(file.id, file.revision, path, content);
      return;
    } catch (error) {
      if (hasCode(error, "ENTRY_CHANGED")) {
        // The next round reads its new version.
        return;
      }
      if (!hasCode(error, "ENTRY_EXISTS")) {
        throw error;
      }
    }
    // An earlier try can have stored the plain file and then stopped.
    if (await sameContent(await fetchContent({ sourceId: MY_FILES, path }), content)) {
      await deleteFile(file);
      return;
    }
    taken.add(path);
  }
}

async function removeVault(): Promise<void> {
  const header = JSON.stringify(await fetchVault());
  await deleteVault(JSON.parse(attempt(() => requireKey().disable(header))));
  await checkEverywhere();
}
