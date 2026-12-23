import { register } from "@web/api/routes/accounts";
import Button from "@web/components/Button/Button";
import { Field } from "@web/components/Form/Field";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Notice } from "@web/components/Notice/Notice";
import { AuthCard } from "@web/components/Session/AuthCard";
import { ChangeServer } from "@web/components/Session/ChangeServer";
import { useAction } from "@web/hooks/useAction";
import { passwordProblem } from "@web/session/password";
import { storeToken } from "@web/session/token";
import { type FC, useState } from "react";

type RegisterCardProps = {
  /** The first account needs the setup token and becomes the administrator. */
  isFirst: boolean;
  onSignIn?: () => void;
};

export const RegisterCard: FC<RegisterCardProps> = ({ isFirst, onSignIn }) => {
  const [username, setUsername] = useState("");
  const [displayName, setDisplayName] = useState("");
  const [password, setPassword] = useState("");
  const [repeated, setRepeated] = useState("");
  const [setupToken, setSetupToken] = useState("");
  const [problem, setProblem] = useState<string>();
  const { isRunning, error, run } = useAction();
  const title = isFirst ? "Create the Administrator" : "Create Account";

  const submit = () => {
    const found = passwordProblem(password, repeated);
    setProblem(found);
    if (!found) {
      run(async () => {
        const session = await register({
          username: username.trim(),
          displayName: displayName.trim() || username.trim(),
          password,
          setupToken: isFirst ? setupToken.trim() : undefined,
        });
        storeToken(session.token, username.trim());
      });
    }
  };

  return (
    <AuthCard title={title}>
      <PageTitle page={title} />
      <form
        className="flex flex-col gap-4"
        onSubmit={(event) => {
          event.preventDefault();
          submit();
        }}
      >
        {isFirst && (
          <Field
            label="Setup Token"
            hint="The value of AUTH_SETUP_TOKEN on the server."
            type="password"
            autoComplete="off"
            required
            value={setupToken}
            onChange={(event) => setSetupToken(event.target.value)}
          />
        )}
        <Field
          label="Username"
          autoComplete="username"
          autoCapitalize="none"
          required
          value={username}
          onChange={(event) => setUsername(event.target.value)}
        />
        <Field
          label="Display Name"
          autoComplete="name"
          value={displayName}
          onChange={(event) => setDisplayName(event.target.value)}
        />
        <Field
          label="Password"
          type="password"
          autoComplete="new-password"
          required
          value={password}
          onChange={(event) => setPassword(event.target.value)}
        />
        <Field
          label="Repeat Password"
          type="password"
          autoComplete="new-password"
          required
          value={repeated}
          onChange={(event) => setRepeated(event.target.value)}
        />
        {(problem ?? error) && <Notice tone="error">{problem ?? error}</Notice>}
        <Button type="submit" className="sm:h-10" disabled={isRunning}>
          {isRunning ? "Creating" : "Create Account"}
        </Button>
      </form>
      {onSignIn && (
        <Button variant="secondary" onClick={onSignIn}>
          Sign In Instead
        </Button>
      )}
      <ChangeServer />
    </AuthCard>
  );
};
