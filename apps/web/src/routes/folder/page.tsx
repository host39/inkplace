import type { SourceDto } from "@inkspace/contracts";
import { describeError, hasCode } from "@web/api/client";
import Button from "@web/components/Button/Button";
import { ArrivedFiles } from "@web/components/Encryption/ArrivedFiles";
import { WaitingFiles } from "@web/components/Encryption/WaitingFiles";
import { FileList } from "@web/components/Files/FileList";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { SourceBadge } from "@web/components/Icon/SourceBadge";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Chips } from "@web/components/Lists/Chips";
import { EmptyState } from "@web/components/Lists/EmptyState";
import { ListTools } from "@web/components/Lists/ListTools";
import { Notice } from "@web/components/Notice/Notice";
import { CreateButton } from "@web/components/Shell/CreateButton";
import { DefaultLoading } from "@web/components/Suspense/DefaultLoading";
import { useRemote } from "@web/hooks/useRemote";
import { useLibrary } from "@web/library/context";
import { fetchEntries } from "@web/library/documents";
import { KIND_NAMES, KINDS, MY_FILES, type SortOrder, sortEntries } from "@web/library/files";
import { useOpenFolder } from "@web/library/useFolder";
import NotFoundPage from "@web/routes/not-found/page";
import { folderPath } from "@web/routes/path";
import { type FC, useState } from "react";
import { Link } from "react-router-dom";

const Breadcrumb: FC<{ source: SourceDto; path: string }> = ({ source, path }) => {
  const names = path.split("/").filter(Boolean);
  const steps = [
    { name: source.name, path: "" },
    ...names.map((name, index) => ({ name, path: names.slice(0, index + 1).join("/") })),
  ];
  return (
    <nav aria-label="Folder" className="min-w-0">
      <ol className="flex flex-wrap items-center gap-x-1.5 text-xl">
        <li className="flex">
          <SourceBadge source={source} size="large" />
        </li>
        {steps.map((step, index) => (
          <li key={step.path} className="flex min-w-0 items-center gap-1.5">
            {index > 0 && <LineIcon name="chevronRight" className="size-4 text-muted" />}
            {index === steps.length - 1 ? (
              <h1 aria-current="page" className="page-heading break-words">
                {step.name}
              </h1>
            ) : (
              <Link
                to={folderPath({ sourceId: source.id, path: step.path })}
                className="text-muted hover:underline"
              >
                {step.name}
              </Link>
            )}
          </li>
        ))}
      </ol>
    </nav>
  );
};

const FolderContent: FC<{ source: SourceDto; path: string }> = ({ source, path }) => {
  const { revision, refresh, openDialog } = useLibrary();
  const [order, setOrder] = useState<SortOrder>("name");
  const [kind, setKind] = useState<(typeof KINDS)[number]>();
  const { data, error } = useRemote(
    `${source.id}/${path}`,
    (signal) => fetchEntries({ sourceId: source.id, path }, signal),
    revision
  );
  const entries = data?.filter((entry) => !kind || entry.isFolder || entry.kind === kind);

  return (
    <div className="flex flex-col gap-4">
      <PageTitle page={path.split("/").pop() || source.name} />
      <div className="flex flex-wrap items-center justify-between gap-3">
        <Breadcrumb source={source} path={path} />
        <ListTools order={order} onOrder={setOrder} />
      </div>
      <div className="-mx-4 flex items-center gap-3 overflow-x-auto px-4 md:mx-0 md:px-0">
        <Chips
          label="Type"
          hasAll
          value={kind}
          options={KINDS.map((option) => ({ value: option, label: KIND_NAMES[option].many }))}
          onChange={setKind}
        />
        {!source.isWritable && <span className="pill bg-hover text-muted">Read Only</span>}
      </div>
      {source.id === MY_FILES && <WaitingFiles />}
      {source.id === MY_FILES && <ArrivedFiles />}
      {!!error && (
        <Notice
          tone="error"
          actions={
            <>
              {hasCode(error, "SOURCE_SIGN_IN_EXPIRED") && (
                <Button variant="secondary" onClick={() => openDialog({ type: "connect" })}>
                  Sign In Again
                </Button>
              )}
              {hasCode(error, "LOCKED") ? (
                <Button variant="secondary" onClick={() => openDialog({ type: "unlock" })}>
                  Unlock
                </Button>
              ) : (
                <Button variant="secondary" onClick={refresh}>
                  Try Again
                </Button>
              )}
            </>
          }
        >
          {describeError(error)}
        </Notice>
      )}
      {entries && entries.length > 0 && (
        <FileList label="Files" entries={sortEntries(entries, order)} />
      )}
      {entries?.length === 0 && (
        <EmptyState title="No Documents Here">
          {source.isWritable && (
            <Button onClick={() => openDialog({ type: "create", kind: kind ?? "document" })}>
              Create
            </Button>
          )}
        </EmptyState>
      )}
      {!data && !error && <DefaultLoading />}
      <CreateButton />
    </div>
  );
};

const FolderPage: FC = () => {
  const folder = useOpenFolder();
  const source = useLibrary().findSource(folder?.sourceId ?? "");
  return source && folder ? (
    <FolderContent key={source.id} source={source} path={folder.path} />
  ) : (
    <NotFoundPage />
  );
};

export default FolderPage;
