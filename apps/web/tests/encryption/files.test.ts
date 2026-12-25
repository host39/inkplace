import { readFile as readDisk } from "node:fs/promises";
import { afterEach, beforeAll, beforeEach, expect, rstest, test } from "@rstest/core";
import wasm, { Vault } from "@wasm/vault";
import { refusal } from "@web/api/client";
import { addFile, listFiles, listFolder, readFile, saveFile } from "@web/encryption/files";
import { encryptPlainFiles, turnOffEncryption } from "@web/encryption/switch";

type Stored = { id: string; revision: number; kid: string; sealed: string; contentId: string };

const key = rstest.hoisted(() => ({ current: undefined as Vault | undefined }));
const memory = rstest.hoisted(() => ({ isSettled: false, arrived: [] as string[] }));

rstest.mock("@web/encryption/vault", () => ({
  requireKey: () => key.current,
  endVault: async () => {
    throw refusal("No.", "VAULT_IN_USE");
  },
  getVault: () => ({ lock: "open" }),
  setWaiting: () => undefined,
  checkVault: async () => undefined,
  checkEverywhere: async () => undefined,
  isSettled: () => memory.isSettled,
  noteSettled: (isDone: boolean) => {
    memory.isSettled = isDone;
  },
  noteArrived: (name: string) => memory.arrived.push(name),
}));

/** What a server would hold: nothing that it can read. */
let files: Map<string, Stored>;
let contents: Map<string, Uint8Array>;
let plain: Map<string, string>;
let requests: string[];

function answer(data: unknown, status = 200): Response {
  return Response.json({ data }, { status });
}

function refuse(status: number, code: string): Response {
  return Response.json({ error: "No.", code }, { status });
}

async function restore(id: string, path: string, body: RequestInit["body"]): Promise<Response> {
  plain.set(path, await new Response(body).text());
  files.delete(id);
  const entry = { sourceId: "my-files", path, name: path, isFolder: false, size: 1 };
  return answer({ ...entry, isReachable: true, canWrite: true });
}

function findPlain(path: string): Response {
  const content = plain.get(path);
  return content === undefined ? refuse(404, "ENTITY_NOT_FOUND") : new Response(content);
}

function find(id: string): Response {
  const content = contents.get(files.get(id)?.contentId ?? "");
  return new Response(content?.slice());
}

async function serve(url: URL, request: RequestInit): Promise<Response> {
  const [, , route, id = "", part] = url.pathname.split("/");
  const { method = "GET", body } = request;
  if (route === "documents") {
    const file = { isFolder: false, size: 1, isReachable: true, canWrite: true };
    const documents = [...plain.keys()].map((path) => ({
      ...file,
      sourceId: "my-files",
      path,
      name: path,
    }));
    return answer({ documents, sources: [] });
  }
  if (route === "sources") {
    return findPlain(url.searchParams.get("path") ?? "");
  }
  if (route === "encrypted-content") {
    const contentId = crypto.randomUUID();
    contents.set(contentId, new Uint8Array(await new Response(body).arrayBuffer()));
    return answer({ contentId }, 201);
  }
  if (part === "content") {
    return find(id);
  }
  if (part === "restore") {
    return restore(id, url.searchParams.get("path") ?? "", body);
  }
  if (method === "PUT") {
    const { revision = 0, replaces, ...sealed } = JSON.parse(String(body));
    if ((files.get(id)?.revision ?? 0) !== revision) {
      return refuse(422, "ENTRY_CHANGED");
    }
    if (replaces && !plain.delete(replaces)) {
      return refuse(404, "ENTITY_NOT_FOUND");
    }
    const file = { id, revision: revision + 1, ...sealed };
    files.set(id, file);
    return answer(file);
  }
  const list = [...files.values()];
  return Response.json({ items: list, total: list.length });
}

beforeAll(async () => {
  const module = await readDisk(new URL("../../wasm/vault_bg.wasm", import.meta.url));
  await wasm({ module_or_path: module });
});

beforeEach(() => {
  files = new Map();
  contents = new Map();
  plain = new Map();
  requests = [];
  memory.isSettled = false;
  memory.arrived = [];
  key.current = Vault.generate();
  rstest.stubGlobal("localStorage", { getItem: () => "session" });
  rstest.stubGlobal("window", new EventTarget());
  rstest.stubGlobal("navigator", {
    locks: { request: (_name: string, task: () => unknown) => task() },
  });
  rstest.stubGlobal("fetch", (url: string, request: RequestInit = {}) => {
    requests.push(`${url} ${typeof request.body === "string" ? request.body : ""}`);
    return serve(new URL(url), request);
  });
  rstest.spyOn(console, "warn").mockImplementation(() => undefined);
});

afterEach(() => {
  rstest.unstubAllGlobals();
});

test("the server sees neither names nor content", async () => {
  const text = "The secret plan. ".repeat(20_000);
  const file = await addFile("Projects/Secret.docx", new Blob([text]));
  expect(await (await readFile(file)).text()).toBe(text);

  const [listed] = (await listFiles()).files;
  expect(listed).toEqual(file);
  const seen = requests.join() + [...contents.values()].map((bytes) => Buffer.from(bytes)).join();
  expect(seen).not.toMatch(/secret|projects/i);
});

test("a record never opens with the content of another version", async () => {
  const first = await addFile("Plan.docx", new Blob(["first"]));
  const old = files.get(first.id)?.contentId ?? "";
  const next = await saveFile({ path: first.path, content: new Blob(["next"]), before: first });
  expect(next.revision).toBe(2);
  expect(await (await readFile(next)).text()).toBe("next");

  const stored = files.get(first.id);
  files.set(first.id, { ...stored, contentId: old } as Stored);
  await expect(readFile(next)).rejects.toThrow();
});

test("a save over a version from elsewhere is refused", async () => {
  const file = await addFile("Plan.docx", new Blob(["first"]));
  await saveFile({ path: file.path, content: new Blob(["elsewhere"]), before: file });
  const late = saveFile({ path: file.path, content: new Blob(["mine"]), before: file });
  await expect(late).rejects.toMatchObject({ code: "ENTRY_CHANGED" });
});

test("files of another key count as unreadable", async () => {
  await addFile("Plan.docx", new Blob(["text"]));
  key.current = Vault.generate();
  expect(await listFiles()).toEqual({ files: [], unreadable: 1 });
});

test("refuses names that a plain file could not have", async () => {
  for (const path of [
    "../Plan.docx",
    "a//Plan.docx",
    ".docx",
    "Plan.exe",
    `${"a".repeat(255)}.docx`,
  ]) {
    await expect(addFile(path, new Blob(["text"])), path).rejects.toThrow();
  }
});

test("two files that got the same name both show", async () => {
  for (const text of ["one", "two"]) {
    await saveFile({ path: "Plan.docx", content: new Blob([text]) });
  }
  const names = (await listFiles()).files.map((file) => file.path);
  expect(names).toEqual(["Plan.docx", "Plan (2).docx"]);
});

test("a folder shows its files and the folders in it", async () => {
  for (const path of ["Top.docx", "Work/Plan.docx", "Work/Old/Past.docx"]) {
    await addFile(path, new Blob(["text"]));
  }
  const { files: all } = await listFiles();
  const names = (folder: string) => listFolder(all, folder).map((entry) => entry.path);
  expect(names("")).toEqual(["Work", "Top.docx"]);
  expect(names("Work")).toEqual(["Work/Old", "Work/Plan.docx"]);
});

test("encrypts plain files once, whatever an earlier try left", async () => {
  await addFile("Done.docx", new Blob(["done"]));
  await addFile("Other.docx", new Blob(["other"]));
  plain.set("Plan.docx", "plan").set("Other.docx", "another text");
  expect(await encryptPlainFiles()).toBe(true);
  expect(plain.size).toBe(0);
  const { files: all } = await listFiles();
  const names = all.map((file) => file.path).toSorted();
  expect(names).toEqual(["Done.docx", "Other (2).docx", "Other.docx", "Plan.docx"]);
});

test("a file that the server makes up later tells it nothing and is named", async () => {
  await addFile("Taxes.docx", new Blob(["a guess"]));
  await encryptPlainFiles();
  requests = [];

  plain.set("Taxes.docx", "a guess");
  expect(await encryptPlainFiles()).toBe(true);
  expect(requests.filter((request) => /[0-9a-f-]{36}\/content/.test(request))).toEqual([]);
  expect((await listFiles()).files).toHaveLength(2);
  expect(memory.arrived).toEqual(["Taxes (2).docx"]);
});

test("files are encrypted again when the server refuses to turn encryption off", async () => {
  await addFile("Plan.docx", new Blob(["plan"]));
  await expect(turnOffEncryption()).rejects.toMatchObject({ code: "VAULT_IN_USE" });
  expect([...plain]).toEqual([["Plan.docx", "plan"]]);
  expect(files.size).toBe(0);

  expect(await encryptPlainFiles()).toBe(true);
  expect(plain.size).toBe(0);
  const [file] = (await listFiles()).files;
  expect(file?.path).toBe("Plan.docx");
  expect(memory.arrived).toEqual([]);
});
