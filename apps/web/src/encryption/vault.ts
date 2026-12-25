// The key of an encrypted account (`docs/adr/009-end-to-end-encryption.md`). It is only in the
// memory of the open tabs of this browser. The server keeps it sealed with the password, the
// recovery key and the security keys of the person.

import type { VaultResponse } from "@rsauth/contracts";
import type { Vault as VaultKey } from "@wasm/vault";
import { describeError, refusal } from "@web/api/client";
import { type PasswordKeys, signIn, signOut } from "@web/api/routes/accounts";
import {
  changeVault,
  checkDeleteVault,
  createVault,
  deleteVault,
  fetchEncryption,
  fetchNextEpoch,
  fetchRetiredKeys,
  fetchVault,
} from "@web/api/routes/encryption";
import { readMemory, writeMemory } from "@web/encryption/memory";
import { attempt, loadModule } from "@web/encryption/module";
import { announce, askForKey, listen } from "@web/encryption/tabs";
import { log } from "@web/logging";
import { useSyncExternalStore } from "react";

export type Vault = {
  /** `doubtful` when only the person can know whether the server is right. Then nothing is sent. */
  lock: "off" | "locked" | "open" | "doubtful";
  /** `false` when this server does not offer encryption. */
  isAvailable: boolean;
  /** Where the editor for encrypted documents is. */
  editorUrl?: string;
  header?: VaultResponse;
  doubt?: string;
  /** With a signed end of the key: the lowest epoch that a vault can have after it. */
  epochAfterEnd?: number;
  /** Files that an open editor still holds, so they are not encrypted yet. */
  waiting: string[];
  /** Files that came unencrypted although everything was encrypted. */
  arrived: string[];
};

export type UnlockKind = "password" | "recovery_key" | "security_key";

type Account = { userId: string; username: string; key?: VaultKey };

const UNKNOWN: Vault = { lock: "locked", isAvailable: false, waiting: [], arrived: [] };

const listeners = new Set<() => void>();
let vault = UNKNOWN;
let account: Account | undefined;
/** Of the last password that the person typed, until it is known to open the vault. */
let password: PasswordKeys | undefined;

function publish(change: Partial<Vault>): void {
  vault = { ...vault, ...change };
  for (const listener of listeners) {
    listener();
  }
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

export function getVault(): Vault {
  return vault;
}

export function useVault(): Vault {
  return useSyncExternalStore(subscribe, getVault);
}

/** The account that is signed in, for as long as it stays the same one. */
function currentAccount(): Account {
  if (!account) {
    throw new DOMException("Signed out", "AbortError");
  }
  return account;
}

function checkSame(mine: Account): void {
  if (mine !== account) {
    throw new DOMException("Signed out", "AbortError");
  }
}

export function requireKey(): VaultKey {
  if (!account?.key || vault.lock === "doubtful") {
    throw refusal("Your files are locked. Unlock them first.", "LOCKED");
  }
  return account.key;
}

function setKey(mine: Account, key: VaultKey | undefined): void {
  if (mine.key !== key) {
    mine.key?.free();
    mine.key = key;
  }
}

/** Finds out how the account is encrypted, and unlocks it when that takes no question. */
export async function connectVault(userId: string, username: string): Promise<void> {
  disconnectVault();
  const mine: Account = { userId, username };
  account = mine;
  const { isAvailable, editorUrl } = await fetchEncryption();
  checkSame(mine);
  publish({ ...UNKNOWN, isAvailable, editorUrl });
  await checkVault();
  if (vault.lock === "locked" && password) {
    await openWithPassword(password).catch((error: unknown) =>
      log("warn", "web.vault.password.failed", { reason: String(error) })
    );
  }
  if (vault.lock === "locked") {
    const text = await askForKey(userId);
    checkSame(mine);
    if (text) {
      await importKey(mine, text);
    }
  }
  if (vault.lock === "off") {
    password = undefined;
  }
}

/** Forgets the key. */
export function disconnectVault(): void {
  if (account) {
    setKey(account, undefined);
  }
  account = undefined;
  vault = UNKNOWN;
}

export function forgetPassword(): void {
  password = undefined;
}

/** Compares what the server says with what this browser knows. */
export async function checkVault(): Promise<void> {
  const mine = currentAccount();
  const header = await fetchVault();
  checkSame(mine);
  const memory = readMemory(mine.username);
  // Once there was a key here, only the person ends encryption: with it, or by saying so.
  if (!header && (memory.isOff || !(memory.epoch || mine.key))) {
    setKey(mine, undefined);
    publish({ lock: "off", header, doubt: undefined, waiting: [] });
    return;
  }
  const module = await loadModule();
  const retired = mine.key && mine.key.kid !== header?.kid ? await fetchRetiredKeys() : [];
  checkSame(mine);
  const text = header && JSON.stringify(header);
  try {
    const lock = attempt(() =>
      mine.key
        ? mine.key.standing(memory.epoch, text, JSON.stringify(retired))
        : module.standingWithoutKey(memory.epoch, text)
    ) as Vault["lock"] | "ended";
    if (lock === "ended") {
      const end = retired.find(({ kid }) => kid === mine.key?.kid);
      publish({
        lock: "doubtful",
        header,
        doubt: "The server says that encryption was turned off.",
        epochAfterEnd: end && end.epoch + 1,
      });
      return;
    }
    if (lock === "open" && header) {
      noteEpoch(mine, header);
    } else {
      setKey(mine, undefined);
    }
    publish({ lock, header, doubt: undefined });
  } catch (error) {
    // The key stays. When the server comes back to its senses, nobody has to unlock again.
    publish({ lock: "doubtful", header, doubt: describeError(error), epochAfterEnd: undefined });
  }
}

/** Remembers a vault that a key has checked. */
function noteEpoch({ username }: Account, { epoch }: VaultResponse): void {
  writeMemory(username, { epoch, settled: readMemory(username).settled });
}

/**
 * Believes the server from here on, because the person knows why its answer changed. After an end
 * no file is left to decrypt: the server cannot delete a vault that still has files.
 */
export async function settleDoubt(): Promise<void> {
  const mine = currentAccount();
  const { header, epochAfterEnd } = vault;
  writeMemory(mine.username, header ? {} : { epoch: epochAfterEnd, isOff: true });
  setKey(mine, undefined);
  await checkEverywhere();
}

export async function unlock(kind: UnlockKind, secret: string): Promise<void> {
  await openKey(kind, secret);
  await finishUnlock();
}

async function openKey(kind: UnlockKind, secret: string): Promise<void> {
  const mine = currentAccount();
  const [{ Vault: Key }, header] = await Promise.all([loadModule(), fetchVault()]);
  checkSame(mine);
  if (header) {
    const text = JSON.stringify(header);
    const key = attempt(() => Key.unlock(text, kind, secret, readMemory(mine.username).epoch));
    setKey(mine, key);
    noteEpoch(mine, header);
  }
  await checkVault();
}

/** Takes over the key of another tab. */
async function importKey(mine: Account, text: string): Promise<void> {
  const { Vault: Key } = await loadModule();
  checkSame(mine);
  const key = attempt(() => Key.import(text));
  setKey(mine, key);
  await checkVault();
}

/** Hands the key to the other tabs, and lets the current password open the vault from now on. */
async function finishUnlock(): Promise<void> {
  if (vault.lock !== "open") {
    return;
  }
  const { userId } = currentAccount();
  announce({ type: "key", userId, key: requireKey().export() });
  if (password) {
    const { stays } = password;
    await updateVault((key, header) => key.setPassword(header, stays));
    password = undefined;
  }
}

async function openWithPassword({ opens, stays }: PasswordKeys): Promise<void> {
  await openKey("password", opens);
  if (opens === stays) {
    password = undefined;
  }
  await finishUnlock();
}

export function offerPassword(keys: PasswordKeys): void {
  password = keys;
}

/** Unlocks with the password of the account. */
export async function unlockWithPassword(username: string, text: string): Promise<void> {
  const session = await signIn(username, text);
  endSession(session.token);
  offerPassword(session.password);
  try {
    await openWithPassword(session.password);
  } catch (error) {
    log("warn", "web.vault.password.failed", { reason: String(error) });
    throw refusal(
      "This password does not open your files yet, because it was changed elsewhere. Unlock them another way once, and then it does.",
      "PASSWORD_NOT_LINKED"
    );
  }
}

/** Ends a session that only proved the password. */
export function endSession(token: string): void {
  signOut(token).catch((error: unknown) =>
    log("warn", "web.vault.session.failed", { reason: String(error) })
  );
}

/** Keeps the vault in step with a password that just changed. */
export async function adoptPassword(keys: PasswordKeys): Promise<void> {
  if (vault.lock === "off") {
    return;
  }
  offerPassword(keys);
  if (vault.lock === "open") {
    await finishUnlock();
  } else {
    await openWithPassword(keys);
  }
}

/** Makes the key of an account that is not encrypted yet. */
export async function startVault(
  session: { token: string; password: PasswordKeys },
  recoveryKey: string
): Promise<void> {
  const mine = currentAccount();
  const { Vault: Key } = await loadModule();
  const epoch = Math.max(await fetchNextEpoch(), readMemory(mine.username).epoch);
  const key = Key.generate();
  const { stays } = session.password;
  try {
    const body = attempt(() => key.create(stays, recoveryKey, epoch));
    await createVault(JSON.parse(body), session.token);
  } catch (error) {
    // The answer can get lost although the server has the vault.
    const header = await fetchVault().catch(() => undefined);
    if (header?.kid !== key.kid) {
      key.free();
      throw error;
    }
  }
  checkSame(mine);
  setKey(mine, key);
  await checkVault();
  if (vault.lock !== "open") {
    throw refusal(
      "The server does not keep the key of your files, so nothing was encrypted.",
      "ENCRYPTION_DENIED"
    );
  }
  await finishUnlock();
}

/** Changes how the vault opens. */
export async function updateVault(write: (key: VaultKey, header: string) => string): Promise<void> {
  const { username } = currentAccount();
  const header = JSON.stringify(await fetchVault());
  const body = JSON.parse(attempt(() => write(requireKey(), header)));
  await changeVault(body);
  // A server that keeps the earlier vault after this answer is not believed.
  const memory = readMemory(username);
  writeMemory(username, { ...memory, epoch: Math.max(memory.epoch, body.epoch + 1) });
  await checkEverywhere();
}

/** Deletes the vault, once no file needs it. */
export async function endVault(): Promise<void> {
  const mine = currentAccount();
  const { username } = mine;
  // A signed end stays valid, so a server that refuses does not get one.
  await checkDeleteVault();
  const header = JSON.stringify(await fetchVault());
  const body = JSON.parse(attempt(() => requireKey().disable(header)));
  await deleteVault(body);
  const { epoch } = readMemory(username);
  writeMemory(username, { epoch: Math.max(epoch, body.epoch + 1), isOff: true });
  checkSame(mine);
  setKey(mine, undefined);
  await checkEverywhere();
}

/** Tells the other tabs too that the vault changed. */
export async function checkEverywhere(): Promise<void> {
  await checkVault();
  announce({ type: "changed", userId: currentAccount().userId });
}

export function setWaiting(waiting: string[]): void {
  if (waiting.join("\n") !== vault.waiting.join("\n")) {
    publish({ waiting });
  }
}

/** Whether everything was encrypted with this key before. */
export function isSettled(): boolean {
  return readMemory(currentAccount().username).settled === requireKey().kid;
}

export function noteSettled(isDone: boolean): void {
  const { username } = currentAccount();
  const settled = isDone ? requireKey().kid : undefined;
  writeMemory(username, { ...readMemory(username), settled });
}

export function noteArrived(name: string): void {
  publish({ arrived: [...vault.arrived, name] });
}

export function dismissArrived(): void {
  publish({ arrived: [] });
}

const isMine = (userId: string) => account?.userId === userId;

listen({
  onAsk: (userId) => (isMine(userId) && vault.lock === "open" ? account?.key?.export() : undefined),
  onKey: (userId, text) => {
    if (isMine(userId) && account && vault.lock !== "open") {
      run(importKey(account, text));
    }
  },
  onChange: (userId) => {
    if (isMine(userId)) {
      run(checkVault());
    }
  },
});

function run(task: Promise<void>): void {
  task.catch((error: unknown) => log("warn", "web.vault.tab.failed", { reason: String(error) }));
}
