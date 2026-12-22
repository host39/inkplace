import { describeError, hasCode } from "@web/api/client";
import { addFile, listFiles, type OwnFile, saveFile } from "@web/encryption/files";
import { freePath } from "@web/library/files";
import { log } from "@web/logging";
import { useCallback, useEffect, useRef, useState } from "react";

/** How long to wait for a pause in the changes, and how long at most. */
const PAUSE_MS = 2000;
const LONGEST_MS = 20_000;
const RETRY_MS = 30_000;

export type Saving = {
  /** The file as it was stored the last time. */
  file: OwnFile;
  hasChanges: boolean;
  isSaving: boolean;
  /** Why the last try failed. */
  error?: string;
  /** Somebody stored another version in the meantime, so the person has to choose. */
  isConflict: boolean;
  noteChange: () => void;
  /** Answers whether every change is stored. */
  save: () => Promise<boolean>;
  /** Stores the document next to the other version and goes on with that file. */
  saveCopy: () => Promise<boolean>;
};

/** Stores a document a moment after each change. `read` tells what is on screen. */
export function useSaving(opened: OwnFile, read: () => Promise<Blob>): Saving {
  const [file, setFile] = useState(opened);
  const [hasChanges, setHasChanges] = useState(false);
  const [isSaving, setIsSaving] = useState(false);
  const [error, setError] = useState<string>();
  const [isConflict, setIsConflict] = useState(false);
  const latest = useRef(opened);
  const changedAt = useRef<number>(undefined);
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
  const running = useRef<Promise<boolean>>(undefined);

  const store = useCallback(
    async (write: (content: Blob) => Promise<OwnFile>) => {
      clearTimeout(timer.current);
      setIsSaving(true);
      const noticed = changedAt.current;
      changedAt.current = undefined;
      try {
        latest.current = await write(await read());
        setFile(latest.current);
        setError(undefined);
        setIsConflict(false);
        setHasChanges(changedAt.current !== undefined);
        return changedAt.current === undefined;
      } catch (reason) {
        log("warn", "web.editor.save.failed", { reason: String(reason) });
        changedAt.current ??= noticed;
        setError(describeError(reason));
        const isTaken = hasCode(reason, "ENTRY_CHANGED") || hasCode(reason, "ENTITY_NOT_FOUND");
        setIsConflict(isTaken);
        if (!isTaken) {
          timer.current = setTimeout(() => save.current(), RETRY_MS);
        }
        return false;
      } finally {
        setIsSaving(false);
      }
    },
    [read]
  );

  /** One save after the other. */
  const start = useCallback(
    async (write: (content: Blob) => Promise<OwnFile>) => {
      await running.current;
      running.current = store(write);
      return running.current;
    },
    [store]
  );

  const save = useRef(async () => true);
  save.current = async () => {
    await running.current;
    return changedAt.current === undefined
      ? true
      : start((content) => {
          const before = latest.current;
          return saveFile({ path: before.path, content, before });
        });
  };

  const noteChange = useCallback(() => {
    const now = Date.now();
    changedAt.current ??= now;
    setHasChanges(true);
    clearTimeout(timer.current);
    const wait = Math.min(PAUSE_MS, Math.max(0, changedAt.current + LONGEST_MS - now));
    timer.current = setTimeout(() => save.current(), wait);
  }, []);

  const saveCopy = useCallback(
    () =>
      start(async (content) => {
        const { files } = await listFiles();
        const isTaken = (path: string) => files.some((other) => other.path === path);
        return addFile(freePath(latest.current.path, isTaken), content);
      }),
    [start]
  );

  useEffect(() => () => clearTimeout(timer.current), []);

  // Closing the tab would lose what is not stored yet.
  useEffect(() => {
    if (!hasChanges) {
      return;
    }
    const onLeave = (event: BeforeUnloadEvent) => {
      event.preventDefault();
      save.current();
    };
    window.addEventListener("beforeunload", onLeave);
    return () => window.removeEventListener("beforeunload", onLeave);
  }, [hasChanges]);

  return {
    ...{ file, hasChanges, isSaving, error, isConflict, noteChange, saveCopy },
    save: () => save.current(),
  };
}
