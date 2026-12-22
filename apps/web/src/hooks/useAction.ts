import { describeError } from "@web/api/client";
import { log } from "@web/logging";
import { useCallback, useState } from "react";

export type Action = {
  isRunning: boolean;
  /** What went wrong the last time, for people to read. */
  error?: string;
  /** Runs one task and answers whether it worked. */
  run: (task: () => Promise<unknown>) => Promise<boolean>;
};

/** Something a person starts, with a button that waits and a message when it fails. */
export function useAction(): Action {
  const [isRunning, setIsRunning] = useState(false);
  const [error, setError] = useState<string>();

  const run = useCallback(async (task: () => Promise<unknown>) => {
    setIsRunning(true);
    setError(undefined);
    try {
      await task();
      return true;
    } catch (reason) {
      log("warn", "web.action.failed", { reason: String(reason) });
      setError(describeError(reason));
      return false;
    } finally {
      setIsRunning(false);
    }
  }, []);

  return { isRunning, error, run };
}
