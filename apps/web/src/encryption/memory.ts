// What this browser remembers of the encryption of an account, by its username. It stays after
// signing out, so that a server cannot say later that the account was never encrypted.

import { z } from "zod";

const memorySchema = z.object({
  /** The lowest epoch that a vault can have by now. A key checked it here. */
  epoch: z.number().default(0),
  /** Somebody with the key turned encryption off, so that no vault is an answer to believe. */
  isOff: z.boolean().default(false),
  /** The id of the key that once had encrypted everything. Plain files are not leftovers then. */
  settled: z.string().optional(),
});

type Memory = z.infer<typeof memorySchema>;

const keyOf = (username: string) => `inkspace.encryption.${username.toLowerCase()}`;

export function readMemory(username: string): Memory {
  const text = localStorage.getItem(keyOf(username));
  return memorySchema.parse(text ? JSON.parse(text) : {});
}

export function writeMemory(username: string, memory: Partial<Memory>): void {
  localStorage.setItem(keyOf(username), JSON.stringify(memory));
}

export function clearMemory(username: string): void {
  localStorage.removeItem(keyOf(username));
}
