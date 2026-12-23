// A server that lies about the encryption of an account.

import { readFile as readDisk } from "node:fs/promises";
import { afterEach, beforeAll, beforeEach, expect, rstest, test } from "@rstest/core";
import wasm, { newRecoveryKey } from "@wasm/vault";
import {
  checkVault,
  connectVault,
  disconnectVault,
  endVault,
  getVault,
  settleDoubt,
  startVault,
  unlock,
  updateVault,
} from "@web/encryption/vault";

type Header = { epoch: number; kid: string; slots: object[] };

const NOW = "2026-12-22T00:00:00Z";
const EXPORT_KEY = Buffer.alloc(64, 1).toString("base64url");
const SESSION = { token: "fresh", password: { opens: EXPORT_KEY, stays: EXPORT_KEY } };

let header: Header | undefined;
let retired: object[];
let keepsVaults: boolean;
/** It says that it changed the vault, and did not. */
let ignoresChanges: boolean;
let recoveryKey: string;

function serve(url: URL, { method = "GET", body }: RequestInit): Response {
  const sent = typeof body === "string" ? JSON.parse(body) : undefined;
  const dates = { createdAt: NOW, updatedAt: NOW };
  const answer = (data: unknown) => Response.json({ data });
  switch (`${method} ${url.pathname.replace(/^.*\/auth/, "")}`) {
    case "GET /vault":
      return header
        ? answer({ ...header, ...dates })
        : Response.json({ error: "No vault.", code: "VAULT_MISSING" }, { status: 404 });
    case "GET /vault/next":
      return answer({ epoch: 1 });
    case "GET /vault/retired":
      return Response.json({ items: retired, total: retired.length });
    case "POST /vault": {
      const slots = sent.slots.map((slot: object) => ({ ...slot, stale: false, ...dates }));
      header = keepsVaults ? { ...sent, slots } : undefined;
      return new Response(null, { status: 204 });
    }
    case "PATCH /vault": {
      if (ignoresChanges) {
        return new Response(null, { status: 204 });
      }
      const current = header as Header;
      const { epoch: _, proof: _proof, replace, seal } = sent;
      const slots = current.slots.map((slot) => {
        const next = replace.find(({ id }: { id: string }) => "id" in slot && slot.id === id);
        return next ? { ...next, stale: false, ...dates } : slot;
      });
      header = { ...current, epoch: current.epoch + 1, slots, seal } as Header;
      return new Response(null, { status: 204 });
    }
    default:
      return answer({ isAvailable: true });
  }
}

beforeAll(async () => {
  const module = await readDisk(new URL("../../wasm/vault_bg.wasm", import.meta.url));
  await wasm({ module_or_path: module });
});

beforeEach(async () => {
  header = undefined;
  retired = [];
  keepsVaults = true;
  ignoresChanges = false;
  recoveryKey = newRecoveryKey();
  const stored = new Map<string, string>();
  rstest.stubGlobal("localStorage", {
    getItem: (name: string) => stored.get(name) ?? null,
    setItem: (name: string, value: string) => stored.set(name, value),
    removeItem: (name: string) => stored.delete(name),
  });
  rstest.stubGlobal("window", new EventTarget());
  rstest.stubGlobal("fetch", async (url: string, request: RequestInit = {}) =>
    serve(new URL(url, "http://localhost"), request)
  );
  rstest.spyOn(console, "warn").mockImplementation(() => undefined);
  await connectVault("id-1", "Jane");
});

afterEach(() => {
  disconnectVault();
  rstest.unstubAllGlobals();
});

test("a server that drops the new vault does not pass for encrypted", async () => {
  expect(getVault().lock).toBe("off");
  keepsVaults = false;
  await expect(startVault(SESSION, recoveryKey)).rejects.toMatchObject({
    code: "ENCRYPTION_DENIED",
  });
});

test("a server cannot say that the account was never encrypted", async () => {
  await startVault(SESSION, recoveryKey);
  expect(getVault().lock).toBe("open");
  header = undefined;
  await checkVault();
  expect(getVault().lock).toBe("doubtful");

  // Not at the next sign-in either, and not under another id.
  for (const id of ["id-1", "id-2"]) {
    await connectVault(id, "jane");
    expect(getVault().lock, id).toBe("doubtful");
  }
  await connectVault("id-3", "Joe");
  expect(getVault().lock).toBe("off");

  await connectVault("id-1", "Jane");
  await settleDoubt();
  expect(getVault().lock).toBe("off");
});

test("a vault from before encryption was turned off does not come back", async () => {
  await startVault(SESSION, recoveryKey);
  const old = header as Header;
  let request = "";
  await updateVault((key, text) => {
    request = key.disable(text);
    return key.setPassword(text, EXPORT_KEY);
  });
  // The proof is for the header that the key was disabled at.
  header = undefined;
  const { retiredSeal } = JSON.parse(request);
  retired = [{ kid: old.kid, epoch: old.epoch, seal: retiredSeal, retiredAt: NOW }];
  await checkVault();
  expect(getVault().lock).toBe("off");
  await connectVault("id-1", "Jane");
  expect(getVault().lock).toBe("off");

  header = old;
  await checkVault();
  expect(getVault().lock).toBe("doubtful");
  await expect(unlock("recovery_key", recoveryKey)).rejects.toThrow();

  // Turning encryption on again is another matter.
  header = undefined;
  await checkVault();
  expect(getVault().lock).toBe("off");
  await startVault(SESSION, recoveryKey);
  expect(getVault().lock).toBe("open");
});

test("a server that says that the vault changed cannot keep the earlier one", async () => {
  await startVault(SESSION, recoveryKey);
  ignoresChanges = true;
  await updateVault((key, text) => key.setPassword(text, EXPORT_KEY));
  expect(getVault().lock).toBe("doubtful");
  await connectVault("id-1", "Jane");
  expect(getVault().lock).toBe("doubtful");
  await expect(unlock("recovery_key", recoveryKey)).rejects.toThrow();
});

test("a vault that this browser deleted does not come back", async () => {
  await startVault(SESSION, recoveryKey);
  // The server of this test answers without deleting anything.
  await endVault();
  expect(getVault().lock).toBe("doubtful");
  await connectVault("id-1", "Jane");
  await expect(unlock("recovery_key", recoveryKey)).rejects.toThrow();
  header = undefined;
  await checkVault();
  expect(getVault().lock).toBe("off");
});
