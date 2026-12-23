import { signIn } from "@web/api/routes/accounts";
import Button from "@web/components/Button/Button";
import { Field } from "@web/components/Form/Field";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Notice } from "@web/components/Notice/Notice";
import { AuthCard } from "@web/components/Session/AuthCard";
import { ChangeServer } from "@web/components/Session/ChangeServer";
import { offerPassword } from "@web/encryption/vault";
import { useAction } from "@web/hooks/useAction";
import { storeToken } from "@web/session/token";
import { type FC, useState } from "react";

type SignInCardProps = {
  /** Absent when nobody can sign up. */
  onSignUp?: () => void;
};

export const SignInCard: FC<SignInCardProps> = ({ onSignUp }) => {
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const { isRunning, error, run } = useAction();

  return (
    <AuthCard title="Sign In to Your Server">
      <PageTitle page="Sign In" />
      <form
        className="flex flex-col gap-4"
        onSubmit={(event) => {
          event.preventDefault();
          run(async () => {
            const session = await signIn(username.trim(), password);
            offerPassword(session.password);
            storeToken(session.token, username.trim());
          });
        }}
      >
        <Field label="Server Address" value={window.location.origin} readOnly tabIndex={-1} />
        <Field
          label="Username"
          autoComplete="username"
          autoCapitalize="none"
          required
          autoFocus
          value={username}
          onChange={(event) => setUsername(event.target.value)}
        />
        <Field
          label="Password"
          type="password"
          autoComplete="current-password"
          required
          value={password}
          onChange={(event) => setPassword(event.target.value)}
        />
        {error && <Notice tone="error">{error}</Notice>}
        <Button type="submit" className="sm:h-10" disabled={isRunning}>
          {isRunning ? "Signing In" : "Sign In"}
        </Button>
      </form>
      {onSignUp && (
        <Button variant="secondary" onClick={onSignUp}>
          Create Account
        </Button>
      )}
      <ChangeServer />
    </AuthCard>
  );
};
