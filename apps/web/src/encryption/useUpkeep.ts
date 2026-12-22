import { encryptPlainFiles } from "@web/encryption/switch";
import { checkVault, getVault, useVault } from "@web/encryption/vault";
import { log } from "@web/logging";
import { useEffect, useRef } from "react";

/**
 * Notices when another device changed the encryption, and encrypts files that are still plain:
 * those an open editor held, and copies that the server made of them.
 */
export function useUpkeep(revision: number, refresh: () => void): void {
  const { lock } = useVault();
  const shown = useRef(lock);

  useEffect(() => {
    if (shown.current !== lock) {
      shown.current = lock;
      refresh();
    }
  }, [lock, refresh]);

  // biome-ignore lint/correctness/useExhaustiveDependencies: a new `revision` is a reason to look again.
  useEffect(() => {
    const look = async () => {
      if (getVault().isAvailable) {
        await checkVault();
      }
      if (getVault().lock === "open" && (await encryptPlainFiles())) {
        refresh();
      }
    };
    look().catch((error: unknown) =>
      log("warn", "web.encryption.upkeep.failed", { reason: String(error) })
    );
  }, [revision, lock, refresh]);
}
