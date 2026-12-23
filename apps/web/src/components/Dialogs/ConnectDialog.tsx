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
import { isApp } from "@web/device/app";
import { type Action, useAction } from "@web/hooks/useAction";
import { useRemote } from "@web/hooks/useRemote";
import { useLibrary } from "@web/library/context";
import { type FC, useCallback, useState } from "react";

const METHOD_LABELS: Record<SignInMethodDto, string> = {
  browser: "Sign In in the Browser",
  oauth: "Sign In With OAuth2",
};

type ServerCardProps = {
  server: CloudServerDto;
  isChosen: boolean;
  onChoose: () => void;
};

const ServerCard: FC<ServerCardProps> = ({ server, isChosen, onChoose }) => (
  <button
    type="button"
    aria-pressed={isChosen}
    className={`flex min-h-[70px] min-w-0 items-center gap-3 rounded-lg border-2 p-3 text-left ${
      isChosen ? "border-accent bg-accent-soft" : "border-line hover:bg-hover"
    }`}
    onClick={onChoose}
  >
    <SourceBadge kind={server.kind} size="huge" />
    <span className="min-w-0">
      <span className="block truncate text-[13px] font-semibold">{server.name}</span>
      <span className="block truncate text-xs text-muted">{new URL(server.url).host}</span>
    </span>
  </button>
);

type SignInProps = {
  server: CloudServerDto;
  action: Action;
  onStarted: (signIn: StartedSignInDto) => void;
};

/** OAuth2 leads through pages of the other server, which the window of an app does not show. */
const methodsOf = ({ signInMethods }: CloudServerDto) =>
  isApp ? signInMethods.filter((method) => method !== "oauth") : signInMethods;

const SignInButtons: FC<SignInProps> = ({ server, action, onStarted }) => {
  const start = (method: SignInMethodDto) =>
    action.run(async () => {
      const signIn = await startSignIn({ serverId: server.id, method });
      if (signIn.ticket) {
        onStarted(signIn);
      } else {
        // OAuth2 comes back to the page for connections.
        window.location.assign(signIn.url);
      }
    });
  return (
    <div className="flex flex-wrap items-center gap-2">
      {methodsOf(server).map((method) => (
        <Button
          key={method}
          variant="secondary"
          disabled={action.isRunning}
          onClick={() => start(method)}
        >
          {METHOD_LABELS[method]}
        </Button>
      ))}
      <span className="text-[13px] text-muted">or use an app password.</span>
    </div>
  );
};

/** Connects an account of the person on a server that the operator listed. */
export const ConnectDialog: FC = () => {
  const { openDialog, refresh } = useLibrary();
  const { data: servers, error: loadError } = useRemote("servers", fetchServers);
  const [chosenId, setChosenId] = useState<string>();
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [started, setStarted] = useState<StartedSignInDto>();
  const action = useAction();
  const server = servers?.find(({ id }) => id === chosenId) ?? servers?.[0];
  const close = useCallback(() => openDialog(undefined), [openDialog]);

  const onConnected = useCallback(() => {
    refresh();
    close();
  }, [refresh, close]);

  const connect = async () => {
    const account = { serverId: server?.id ?? "", username: username.trim(), password };
    if (await action.run(() => connectAccount(account))) {
      onConnected();
    }
  };

  const choose = ({ id }: CloudServerDto) => {
    setChosenId(id);
    setStarted(undefined);
    // An app password belongs to one server and must not reach another.
    setPassword("");
  };

  const hasForm = server && !started;
  return (
    <Modal
      title="Add Source"
      onClose={close}
      onSubmit={hasForm ? connect : undefined}
      footer={
        hasForm && (
          <>
            <Button variant="secondary" onClick={close}>
              Cancel
            </Button>
            <Button type="submit" disabled={action.isRunning}>
              {action.isRunning ? "Connecting" : "Add Source"}
            </Button>
          </>
        )
      }
    >
      <div className="flex flex-col gap-4">
        {!!loadError && <Notice tone="error">{describeError(loadError)}</Notice>}
        {!servers && !loadError && <DefaultLoading />}
        {servers?.length === 0 && (
          <p>
            The administrator of this server adds folders, Nextcloud and OxiCloud in{" "}
            <code>SOURCES_FILE</code>. There is no server to connect to yet.
          </p>
        )}
        {servers && servers.length > 0 && (
          <fieldset aria-label="Server" className="grid gap-2.5 sm:grid-cols-3">
            {servers.map((option) => (
              <ServerCard
                key={option.id}
                server={option}
                isChosen={option.id === server?.id}
                onChoose={() => choose(option)}
              />
            ))}
          </fieldset>
        )}
        {server && started && (
          <BrowserSignIn serverName={server.name} signIn={started} onConnected={onConnected} />
        )}
        {hasForm && (
          <>
            <Field label="Server Address" value={server.url} readOnly />
            {methodsOf(server).length > 0 && (
              <SignInButtons server={server} action={action} onStarted={setStarted} />
            )}
            <div className="grid gap-4 sm:grid-cols-2">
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
            </div>
            {action.error && <Notice tone="error">{action.error}</Notice>}
          </>
        )}
      </div>
    </Modal>
  );
};
