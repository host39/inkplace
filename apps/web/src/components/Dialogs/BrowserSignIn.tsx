import type { StartedSignInDto } from "@inkspace/contracts";
import { describeError } from "@web/api/client";
import { pollSignIn } from "@web/api/routes/connections";
import { Notice } from "@web/components/Notice/Notice";
import { type FC, useEffect, useState } from "react";

type BrowserSignInProps = {
  serverName: string;
  signIn: StartedSignInDto;
  onConnected: () => void;
};

const DEFAULT_INTERVAL_SECONDS = 3;

/** Waits while the person agrees on a page of their own server. */
export const BrowserSignIn: FC<BrowserSignInProps> = ({ serverName, signIn, onConnected }) => {
  const [error, setError] = useState<string>();
  const { ticket, intervalSeconds = DEFAULT_INTERVAL_SECONDS } = signIn;

  useEffect(() => {
    if (!ticket) {
      return;
    }
    const controller = new AbortController();
    let timer: ReturnType<typeof setTimeout>;
    const poll = async () => {
      try {
        const { connection } = await pollSignIn(ticket, controller.signal);
        if (controller.signal.aborted) {
          return;
        }
        if (connection) {
          onConnected();
        } else {
          timer = setTimeout(poll, intervalSeconds * 1000);
        }
      } catch (reason) {
        if (!controller.signal.aborted) {
          setError(describeError(reason));
        }
      }
    };
    timer = setTimeout(poll, intervalSeconds * 1000);
    return () => {
      controller.abort();
      clearTimeout(timer);
    };
  }, [ticket, intervalSeconds, onConnected]);

  if (error) {
    return <Notice tone="error">{error}</Notice>;
  }
  return (
    <div className="flex flex-col items-start gap-3">
      <a
        href={signIn.url}
        target="_blank"
        rel="noreferrer"
        className="inline-flex h-11 items-center rounded bg-accent px-4 font-medium text-on-accent hover:opacity-90 sm:h-9"
      >
        Open {serverName}
      </a>
      {signIn.userCode && (
        <p>
          Code <strong className="font-semibold tracking-widest">{signIn.userCode}</strong>
        </p>
      )}
      <p role="status" className="text-muted">
        Waiting for you to agree there.
      </p>
    </div>
  );
};
