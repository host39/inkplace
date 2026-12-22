import type * as VaultModule from "@wasm/vault";
import { refusal } from "@web/api/client";

type Module = typeof VaultModule;

/** `packages/vault`, which only encrypted accounts need. */
export async function loadModule(): Promise<Module> {
  const module = await import("@wasm/vault");
  await module.default();
  return module;
}

/** The module explains its failures in words for people, with a code as the name. */
export function attempt<T>(task: () => T): T {
  try {
    return task();
  } catch (error) {
    if (error instanceof Error && /^[A-Z_]+$/.test(error.name)) {
      throw refusal(error.message, error.name);
    }
    throw error;
  }
}

async function read(content: Blob, start: number, size: number): Promise<Uint8Array> {
  return new Uint8Array(await content.slice(start, start + size).arrayBuffer());
}

/** Seals the content of `version` of the file `id`, one chunk after the other. */
export async function sealContent(
  key: VaultModule.Vault,
  id: string,
  version: string,
  content: Blob
): Promise<Blob> {
  const module = await loadModule();
  const size = module.contentChunkBytes();
  const sealer = key.sealContent(id, version);
  try {
    const parts = [new Blob([new Uint8Array(sealer.header())])];
    const count = Math.max(1, Math.ceil(content.size / size));
    for (let index = 0; index < count; index++) {
      const chunk = await read(content, index * size, size);
      const sealed = attempt(() => sealer.seal(chunk, index + 1 === count));
      parts.push(new Blob([new Uint8Array(sealed)]));
    }
    return new Blob(parts);
  } finally {
    sealer.free();
  }
}

export async function openContent(
  key: VaultModule.Vault,
  id: string,
  version: string,
  sealed: Blob
): Promise<Blob> {
  const module = await loadModule();
  const start = module.contentHeaderBytes();
  const size = module.sealedChunkBytes();
  const header = await read(sealed, 0, start);
  const opener = attempt(() => key.openContent(id, version, header, sealed.size));
  try {
    const parts: Blob[] = [];
    for (let index = 0; index < opener.chunks(); index++) {
      const chunk = await read(sealed, start + index * size, size);
      parts.push(new Blob([new Uint8Array(attempt(() => opener.open(index, chunk)))]));
    }
    return new Blob(parts);
  } finally {
    opener.free();
  }
}
