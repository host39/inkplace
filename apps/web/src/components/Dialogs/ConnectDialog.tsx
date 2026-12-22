import type { CloudServerDto, SignInMethodDto, StartedSignInDto } from "@inkspace/contracts";
import { describeError } from "@web/api/client";
import { connectAccount, fetchServers, startSignIn } from "@web/api/routes/connections";
import Button from "@web/components/Button/Button";
import { BrowserSignIn } from "@web/components/Dialogs/BrowserSignIn";
import { Field } from "@web/components/Form/Field";
import { SourceBadge } from "@web/components/Icon/SourceBadge";
import { Modal } from "@web/components/Modal/Modal";
import { Notice } from "@web/components/Notice/Notice";
import { DefaultLoading } from "@web/components/Suspense/DefaultLoading";
import { useAction } from "@web/hooks/useAction";
import { useRemote } from "@web/hooks/useRemote";
import { useLibrary } from "@web/library/context";
import { type FC, useCallback, useState } from "react";

const METHOD_LABELS: Record<SignInMethodDto, string> = {
  browser: "Sign In in the Browser",
  oauth: "Sign In With OAuth2",
};

type ServerProps = {
  server: CloudServerDto;
  onConnected: () => void;
};

const AppPassword: FC<ServerProps> = ({ server, onConnected }) => {
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const { isRunning, error, run } = useAction();

  return (
    <form
      className="flex flex-col gap-3"
      onSubmit={async (event) => {
        event.preventDefault();
        const account = { serverId: server.id, username: username.trim(), password };
        if (await run(() => connectAccount(account))) {
          onConnected();
        }
      }}
    >
      <Field
        label="Username"
        autoComplete="off"
        autoCapitalize="none"
        required
        value={username}
        onChange={(event) => setUsername(event.target.value)}
      />
      <Field
        label="App Password"
        type="password"
        autoComplete="off"
        required
        value={password}
        onChange={(event) => setPassword(event.target.value)}
      />
      {error && <Notice tone="error">{error}</Notice>}
      <Button type="submit" variant="secondary" disabled={isRunning} className="self-start">
        {isRunning ? "Connecting" : "Connect"}
      </Button>
    </form>
  );
};

const ServerSignIn: FC<ServerProps> = ({ server, onConnected }) => {
  const [started, setStarted] = useState<StartedSignInDto>();
  const { isRunning, error, run } = useAction();

  const start = (method: SignInMethodDto) =>
    run(async () => {
      const signIn = await startSignIn({ serverId: server.id, method });
      if (signIn.ticket) {
        setStarted(signIn);
      } else {
        // OAuth2 comes back to the page for connections.
        window.location.assign(signIn.url);
      }
    });

  if (started) {
    return <BrowserSignIn serverName={server.name} signIn={started} onConnected={onConnected} />;
  }
  return (
    <div className="flex flex-col gap-4">
      <div className="flex flex-wrap gap-2">
        {server.signInMethods.map((method) => (
          <Button key={method} disabled={isRunning} onClick={() => start(method)}>
            {METHOD_LABELS[method]}
          </Button>
        ))}
      </div>
      {error && <Notice tone="error">{error}</Notice>}
      <details className="border-t border-line pt-3">
        <summary className="font-medium">Use an App Password</summary>
        <div className="pt-3">
          <AppPassword server={server} onConnected={onConnected} />
        </div>
      </details>
    </div>
  );
};

export const ConnectDialog: FC = () => {
  const { openDialog, refresh } = useLibrary();
  const { data: servers, error } = useRemote("servers", fetchServers);
  const [chosen, setChosen] = useState<CloudServerDto>();
  const server = chosen ?? (servers?.length === 1 ? servers[0] : undefined);

  const onConnected = useCallback(() => {
    refresh();
    openDialog(undefined);
  }, [refresh, openDialog]);

  return (
    <Modal
      title={server ? `Connect ${server.name}` : "Add Source"}
      onClose={() => openDialog(undefined)}
    >
      {!!error && <Notice tone="error">{describeError(error)}</Notice>}
      {!servers && !error && <DefaultLoading />}
      {servers?.length === 0 && (
        <p>
          The administrator of this server adds folders, Nextcloud and OxiCloud in{" "}
          <code>SOURCES_FILE</code>. There is no server to connect to yet.
        </p>
      )}
      {server ? (
        <div className="flex flex-col gap-4">
          <p className="break-words text-muted">{server.url}</p>
          <ServerSignIn key={server.id} server={server} onConnected={onConnected} />
        </div>
      ) : (
        <ul className="flex flex-col gap-2">
          {servers?.map((option) => (
            <li key={option.id}>
              <button
                type="button"
                className="flex w-full items-center gap-3 rounded-lg border border-line p-3 text-left hover:bg-hover"
                onClick={() => setChosen(option)}
              >
                <SourceBadge source={option} size="large" />
                <span className="min-w-0">
                  <span className="block font-medium">{option.name}</span>
                  <span className="block truncate text-xs text-muted">{option.url}</span>
                </span>
              </button>
            </li>
          ))}
        </ul>
      )}
    </Modal>
  );
};
