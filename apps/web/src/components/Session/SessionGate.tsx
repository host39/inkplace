import type { UserResponse } from "@rsauth/contracts";
import { describeError } from "@web/api/client";
import { fetchMe, fetchSetupStatus, signOut } from "@web/api/routes/accounts";
import Button from "@web/components/Button/Button";
import { ErrorView } from "@web/components/Error/ErrorView";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { AuthCard } from "@web/components/Session/AuthCard";
import { ChangeServer } from "@web/components/Session/ChangeServer";
import { RegisterCard } from "@web/components/Session/RegisterCard";
import { SignInCard } from "@web/components/Session/SignInCard";
import { AppLoading } from "@web/components/Suspense/AppLoading";
import { isApp } from "@web/device/app";
import { connectVault, disconnectVault, forgetPassword } from "@web/encryption/vault";
import { useRemote } from "@web/hooks/useRemote";
import { log } from "@web/logging";
import { type Session, SessionContext } from "@web/session/context";
import { clearToken, readOwner, readToken, subscribeToken } from "@web/session/token";
import {
  type FC,
  type ReactNode,
  useCallback,
  useEffect,
  useMemo,
  useState,
  useSyncExternalStore,
} from "react";

const Unreachable: FC<{ error: unknown; onRetry: () => void }> = ({ error, onRetry }) => (
  <main className="flex min-h-dvh">
    <ErrorView title="Inkspace Is Unreachable" onRetry={onRetry} action={isApp && <ChangeServer />}>
      {describeError(error)}
    </ErrorView>
  </main>
);

const SignedOut: FC = () => {
  const [isSigningUp, setIsSigningUp] = useState(false);
  const { data: setup, error, reload } = useRemote("setup", fetchSetupStatus);

  if (error) {
    return <Unreachable error={error} onRetry={reload} />;
  }
  if (!setup) {
    return <AppLoading />;
  }
  if (setup.needsSetup) {
    return <RegisterCard isFirst />;
  }
  if (isSigningUp) {
    return <RegisterCard isFirst={false} onSignIn={() => setIsSigningUp(false)} />;
  }
  return (
    <SignInCard onSignUp={setup.registration === "off" ? undefined : () => setIsSigningUp(true)} />
  );
};

const Pending: FC<{ onCheck: () => void; onSignOut: () => void }> = ({ onCheck, onSignOut }) => (
  <AuthCard title="Waiting for Approval">
    <PageTitle page="Waiting for Approval" />
    <p className="text-muted">An administrator has to approve your account first.</p>
    <Button onClick={onCheck}>Check Again</Button>
    <Button variant="secondary" onClick={onSignOut}>
      Sign Out
    </Button>
  </AuthCard>
);

/** The files of an encrypted account would go to the account of somebody else as they are. */
const WrongAccount: FC<{ onSignOut: () => void }> = ({ onSignOut }) => (
  <AuthCard title="Not Your Account">
    <PageTitle page="Not Your Account" />
    <p className="text-muted">
      The server says that this session belongs to somebody else. Sign in again. If this happens
      once more, ask the administrator before you store anything here.
    </p>
    <Button onClick={onSignOut}>Sign Out</Button>
  </AuthCard>
);

/** Pages need to know whether Inkspace Storage are encrypted before they ask for them. */
const EncryptionGate: FC<{ user: UserResponse; children: ReactNode }> = ({ user, children }) => {
  const { data, error, reload } = useRemote("encryption", async () => {
    await connectVault(user.id, user.username);
    return true;
  });
  useEffect(() => disconnectVault, []);
  if (error) {
    return <Unreachable error={error} onRetry={reload} />;
  }
  return data ? children : <AppLoading />;
};

const SignedIn: FC<{ children: ReactNode }> = ({ children }) => {
  const { data, error, reload } = useRemote("me", fetchMe);
  const [changed, setChanged] = useState<UserResponse>();
  const user = changed ?? data;

  const leave = useCallback(async () => {
    try {
      await signOut();
    } catch (reason) {
      // This device forgets the session anyway, and the server ends it by itself later.
      log("warn", "web.session.sign-out.failed", { reason: String(reason) });
    }
    forgetPassword();
    clearToken();
  }, []);

  const session = useMemo<Session | undefined>(
    () => user && { user, setUser: setChanged, signOut: leave },
    [user, leave]
  );

  if (!session) {
    return error ? <Unreachable error={error} onRetry={reload} /> : <AppLoading />;
  }
  if (session.user.username.toLowerCase() !== readOwner()?.toLowerCase()) {
    return <WrongAccount onSignOut={leave} />;
  }
  if (session.user.pending) {
    return <Pending onCheck={reload} onSignOut={leave} />;
  }
  return (
    <SessionContext value={session}>
      <EncryptionGate user={session.user}>{children}</EncryptionGate>
    </SessionContext>
  );
};

/** Shows the app to people who are signed in, at the address they asked for. */
export const SessionGate: FC<{ children: ReactNode }> = ({ children }) => {
  const token = useSyncExternalStore(subscribeToken, readToken);
  // The key drops everything of one account before the next one appears.
  return token ? <SignedIn key={token}>{children}</SignedIn> : <SignedOut />;
};
