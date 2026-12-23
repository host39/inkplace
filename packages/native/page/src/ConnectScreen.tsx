import { type ConnectPage, connect, decline, forget, readPage, trust } from "@page/app";
import { TrustedCertificates } from "@page/TrustedCertificates";
import { TrustSheet } from "@page/TrustSheet";
import Button from "@web/components/Button/Button";
import { Field } from "@web/components/Form/Field";
import { Notice } from "@web/components/Notice/Notice";
import { AuthCard } from "@web/components/Session/AuthCard";
import { AppLoading } from "@web/components/Suspense/AppLoading";
import { type FC, useCallback, useEffect, useRef, useState } from "react";

/** A server that accepts the connection and then says nothing would leave the page waiting. */
const PATIENCE_MS = 25_000;

/** Where the app starts, and where it comes back to when a server or its certificate fails. */
export const ConnectScreen: FC = () => {
  const [page, setPage] = useState<ConnectPage>();
  const [address, setAddress] = useState("");
  const [isConnecting, setIsConnecting] = useState(false);
  const [problem, setProblem] = useState<string>();
  const hasStarted = useRef(false);

  const load = useCallback(async () => {
    const next = await readPage();
    setPage(next);
    setAddress(next.server ? new URL(next.server).origin : "");
    setProblem(next.problem ?? undefined);
    return next;
  }, []);

  /** Leaves this page, and leaves it out of the history too. */
  const go = useCallback((url: string) => {
    setIsConnecting(true);
    window.location.replace(url);
    setTimeout(() => {
      setIsConnecting(false);
      setProblem("The server does not answer. Try again.");
    }, PATIENCE_MS);
  }, []);

  const start = useCallback(
    async (server: string) => {
      setProblem(undefined);
      setIsConnecting(true);
      try {
        go(await connect(server));
      } catch (reason) {
        setIsConnecting(false);
        setProblem(String(reason));
      }
    },
    [go]
  );

  useEffect(() => {
    if (hasStarted.current) {
      return;
    }
    hasStarted.current = true;
    load().then(({ connects, server }) => {
      if (connects && server) {
        start(server);
      }
    });
  }, [load, start]);

  const answer = async (choice: () => Promise<string | null>) => {
    try {
      const url = await choice();
      if (url) {
        go(url);
      } else {
        await load();
      }
    } catch (reason) {
      await load();
      setProblem(String(reason));
    }
  };

  const remove = async (host: string) => {
    try {
      await forget(host);
      await load();
    } catch (reason) {
      setProblem(String(reason));
    }
  };

  // The app that starts shows no form when it knows where to go.
  if (!page || (page.connects && isConnecting && !problem)) {
    return <AppLoading />;
  }
  return (
    <>
      <AuthCard title="Sign In to Your Server">
        <form
          className="flex flex-col gap-4"
          onSubmit={(event) => {
            event.preventDefault();
            start(address);
          }}
        >
          <Field
            label="Server Address"
            type="text"
            inputMode="url"
            autoComplete="url"
            autoCapitalize="none"
            autoCorrect="off"
            spellCheck={false}
            placeholder="https://office.example.com"
            required
            value={address}
            onChange={(event) => setAddress(event.target.value)}
          />
          {problem && <Notice tone="error">{problem}</Notice>}
          <Button type="submit" className="sm:h-10" disabled={isConnecting}>
            {isConnecting ? "Connecting" : "Continue"}
          </Button>
        </form>
        {page.trusted.length > 0 && (
          <TrustedCertificates certificates={page.trusted} onForget={remove} />
        )}
      </AuthCard>
      {page.refused && !isConnecting && (
        <TrustSheet
          certificate={page.refused}
          onTrust={() => answer(trust)}
          onDecline={() => answer(decline)}
        />
      )}
    </>
  );
};
