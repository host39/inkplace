import type { UserResponse } from "@rsauth/contracts";
import { describeError } from "@web/api/client";
import {
  approvePerson,
  fetchPeople,
  rejectPerson,
  setPersonDisabled,
} from "@web/api/routes/accounts";
import Button from "@web/components/Button/Button";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Notice } from "@web/components/Notice/Notice";
import { DefaultLoading } from "@web/components/Suspense/DefaultLoading";
import { useAction } from "@web/hooks/useAction";
import { useRemote } from "@web/hooks/useRemote";
import NotFoundPage from "@web/routes/not-found/page";
import { useSession } from "@web/session/context";
import type { FC } from "react";

type PersonRowProps = {
  person: UserResponse;
  isMe: boolean;
  isBusy: boolean;
  change: (task: () => Promise<void>) => void;
};

function describePerson({ role, disabled, pending }: UserResponse): string {
  if (pending) {
    return "Waiting for Approval";
  }
  if (disabled) {
    return "Disabled";
  }
  return role === "administrator" ? "Administrator" : "Member";
}

const PersonRow: FC<PersonRowProps> = ({ person, isMe, isBusy, change }) => (
  <li className="flex min-h-[60px] flex-wrap items-center gap-3 border-b border-line py-2">
    <div className="min-w-0 flex-1">
      <div className="truncate font-medium">{person.displayName}</div>
      <div className="truncate text-xs text-muted">{person.username}</div>
    </div>
    <span className="text-[13px] text-muted">{describePerson(person)}</span>
    {person.pending && (
      <>
        <Button disabled={isBusy} onClick={() => change(() => approvePerson(person.id))}>
          Approve
        </Button>
        <Button
          variant="secondary"
          disabled={isBusy}
          onClick={() => change(() => rejectPerson(person.id))}
        >
          Reject
        </Button>
      </>
    )}
    {!person.pending && !isMe && (
      <Button
        variant="secondary"
        disabled={isBusy}
        onClick={() => change(() => setPersonDisabled(person.id, !person.disabled))}
      >
        {person.disabled ? "Enable" : "Disable"}
      </Button>
    )}
  </li>
);

const PeopleList: FC = () => {
  const { user } = useSession();
  const { data: people, error: loadError, reload } = useRemote("people", fetchPeople);
  const { isRunning, error, run } = useAction();

  const change = async (task: () => Promise<void>) => {
    await run(task);
    reload();
  };

  return (
    <div className="flex max-w-3xl flex-col gap-3">
      <PageTitle page="People" />
      <h1 className="page-heading">People</h1>
      {error && <Notice tone="error">{error}</Notice>}
      {!!loadError && <Notice tone="error">{describeError(loadError)}</Notice>}
      {!people && !loadError && <DefaultLoading />}
      <ul aria-label="People">
        {people?.map((person) => (
          <PersonRow
            key={person.id}
            person={person}
            isMe={person.id === user.id}
            isBusy={isRunning}
            change={change}
          />
        ))}
      </ul>
    </div>
  );
};

const PeoplePage: FC = () =>
  useSession().user.role === "administrator" ? <PeopleList /> : <NotFoundPage />;

export default PeoplePage;
