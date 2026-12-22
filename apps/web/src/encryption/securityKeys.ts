// Security keys and passkeys as a way to unlock.

import type { UserResponse } from "@rsauth/contracts";
import type { NewSecurityKey } from "@wasm/vault";
import { refusal } from "@web/api/client";
import { fetchVault } from "@web/api/routes/encryption";
import { attempt, loadModule } from "@web/encryption/module";
import { unlock, updateVault } from "@web/encryption/vault";

/** Browsers tie a key to the name of a site, so an address of numbers has none. */
export function hasSecurityKeys(): boolean {
  const isAddress = /^[\d.]+$|^\[/.test(location.hostname);
  return (
    !isAddress &&
    typeof PublicKeyCredential !== "undefined" &&
    typeof PublicKeyCredential.parseRequestOptionsFromJSON === "function"
  );
}

export async function unlockWithSecurityKey(): Promise<void> {
  const [{ askForSecurityKey }, header] = await Promise.all([loadModule(), fetchVault()]);
  const options = attempt(() => askForSecurityKey(JSON.stringify(header), location.hostname));
  await unlock("security_key", await askKey(options));
}

export async function addSecurityKey(user: UserResponse, label: string): Promise<void> {
  const { NewSecurityKey: NewKey } = await loadModule();
  const key = new NewKey(location.hostname);
  try {
    await createCredential(key, user);
    await updateVault((opened, header) => opened.addSecurityKey(header, key, label));
  } finally {
    key.free();
  }
}

async function createCredential(key: NewSecurityKey, user: UserResponse): Promise<void> {
  const header = JSON.stringify(await fetchVault());
  const options = attempt(() => key.askToCreate(header, user.id, user.username));
  const publicKey = PublicKeyCredential.parseCreationOptionsFromJSON(JSON.parse(options));
  const created = await readAnswer(navigator.credentials.create({ publicKey }));
  const question = attempt(() => key.readCreated(created));
  const answer = await askKey(question);
  attempt(() => key.readAnswer(answer));
}

async function askKey(options: string): Promise<string> {
  const publicKey = PublicKeyCredential.parseRequestOptionsFromJSON(JSON.parse(options));
  return readAnswer(navigator.credentials.get({ publicKey }));
}

/** Browsers explain what happened to developers only. */
async function readAnswer(asked: Promise<Credential | null>): Promise<string> {
  const answer = await asked.catch((error: unknown) => {
    if (error instanceof DOMException && error.name === "InvalidStateError") {
      throw refusal("This security key already unlocks your files.", "SECURITY_KEY_KNOWN");
    }
    return null;
  });
  if (answer instanceof PublicKeyCredential) {
    return JSON.stringify(answer.toJSON());
  }
  throw refusal("The security key did not answer. Try again.", "SECURITY_KEY_SILENT");
}
