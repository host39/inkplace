import { changePassword, renameMe } from "@web/api/routes/accounts";
import Button from "@web/components/Button/Button";
import { Field } from "@web/components/Form/Field";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Notice } from "@web/components/Notice/Notice";
import { adoptPassword } from "@web/encryption/vault";
import { useAction } from "@web/hooks/useAction";
import { useSession } from "@web/session/context";
import { passwordProblem } from "@web/session/password";
import { type FC, useState } from "react";

const NameForm: FC = () => {
  const { user, setUser } = useSession();
  const [name, setName] = useState(user.displayName);
  const { isRunning, error, run } = useAction();
  return (
    <form
      className="flex flex-col gap-3"
      onSubmit={(event) => {
        event.preventDefault();
        run(async () => setUser(await renameMe(name.trim())));
      }}
    >
      <Field label="Username" value={user.username} readOnly />
      <Field
        label="Display Name"
        autoComplete="name"
        required
        value={name}
        onChange={(event) => setName(event.target.value)}
      />
      {error && <Notice tone="error">{error}</Notice>}
      <Button
        type="submit"
        className="self-start"
        disabled={isRunning || name.trim() === user.displayName}
      >
        Save Name
      </Button>
    </form>
  );
};

const PasswordForm: FC = () => {
  const { user } = useSession();
  const [current, setCurrent] = useState("");
  const [next, setNext] = useState("");
  const [repeated, setRepeated] = useState("");
  const [problem, setProblem] = useState<string>();
  const [isChanged, setIsChanged] = useState(false);
  const { isRunning, error, run } = useAction();

  const change = async () => adoptPassword(await changePassword(user.username, current, next));
  const submit = async () => {
    const found = passwordProblem(next, repeated);
    setProblem(found);
    setIsChanged(false);
    if (!found && (await run(change))) {
      setIsChanged(true);
      setCurrent("");
      setNext("");
      setRepeated("");
    }
  };

  return (
    <form
      className="flex flex-col gap-3"
      onSubmit={(event) => {
        event.preventDefault();
        submit();
      }}
    >
      <h2 className="text-[15px] font-semibold">Change Password</h2>
      <Field
        label="Current Password"
        type="password"
        autoComplete="current-password"
        required
        value={current}
        onChange={(event) => setCurrent(event.target.value)}
      />
      <Field
        label="New Password"
        type="password"
        autoComplete="new-password"
        required
        value={next}
        onChange={(event) => setNext(event.target.value)}
      />
      <Field
        label="Repeat New Password"
        type="password"
        autoComplete="new-password"
        required
        value={repeated}
        onChange={(event) => setRepeated(event.target.value)}
      />
      {(problem ?? error) && <Notice tone="error">{problem ?? error}</Notice>}
      {isChanged && (
        <Notice tone="info" icon="check">
          Password changed. Your other devices are signed out. Open documents again before you go on
          editing them.
        </Notice>
      )}
      <Button type="submit" className="self-start" disabled={isRunning}>
        Change Password
      </Button>
    </form>
  );
};

const AccountPage: FC = () => (
  <div className="flex max-w-md flex-col gap-8">
    <PageTitle page="Account" />
    <h1 className="page-heading -mb-4">Account</h1>
    <NameForm />
    <PasswordForm />
  </div>
);

export default AccountPage;
