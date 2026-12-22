import { useCallback, useEffect, useRef, useState } from "react";

export type Remote<T> = {
  data?: T;
  error?: unknown;
  isLoading: boolean;
  /** Asks again and keeps showing what is there until the answer comes. */
  reload: () => void;
};

type Answer<T> = { key: string; data?: T; error?: unknown };

/**
 * Loads what `key` stands for. Another key drops the old answer, so nobody sees the files of one
 * folder under the name of another. Without a key nothing loads. A new `revision` asks again.
 */
export function useRemote<T>(
  key: string | undefined,
  load: (signal: AbortSignal) => Promise<T>,
  revision = 0
): Remote<T> {
  const [answer, setAnswer] = useState<Answer<T>>();
  const [turn, setTurn] = useState(0);
  const [pending, setPending] = useState(false);
  const latestLoad = useRef(load);
  latestLoad.current = load;

  // biome-ignore lint/correctness/useExhaustiveDependencies: `turn` and `revision` ask for the same key again.
  useEffect(() => {
    if (key === undefined) {
      return;
    }
    const controller = new AbortController();
    const settle = (next: Answer<T>) => {
      if (!controller.signal.aborted) {
        setAnswer(next);
        setPending(false);
      }
    };
    setPending(true);
    latestLoad.current(controller.signal).then(
      (data) => settle({ key, data }),
      (error: unknown) => settle({ key, error })
    );
    return () => controller.abort();
  }, [key, turn, revision]);

  const reload = useCallback(() => setTurn((current) => current + 1), []);
  const current = answer?.key === key ? answer : undefined;
  return {
    data: current?.data,
    error: current?.error,
    isLoading: key !== undefined && (pending || !current),
    reload,
  };
}
