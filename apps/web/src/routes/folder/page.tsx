import type { DocumentKindDto, SourceDto } from "@inkspace/contracts";
import { codeOf, describeError } from "@web/api/client";
import Button from "@web/components/Button/Button";
import { ArrivedFiles } from "@web/components/Encryption/ArrivedFiles";
import { WaitingFiles } from "@web/components/Encryption/WaitingFiles";
import { FileList } from "@web/components/Files/FileList";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { SourceBadge } from "@web/components/Icon/SourceBadge";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { EmptyState } from "@web/components/Lists/EmptyState";
import { FilterBar } from "@web/components/Lists/FilterBar";
import { ListTools } from "@web/components/Lists/ListTools";
import { Notice } from "@web/components/Notice/Notice";
import { CreateButton } from "@web/components/Shell/CreateButton";
import { StatePill } from "@web/components/Sources/StatePill";
import { TroubleActions } from "@web/components/Sources/TroubleActions";
import { DefaultLoading } from "@web/components/Suspense/DefaultLoading";
import { useRemote } from "@web/hooks/useRemote";
import { useLibrary } from "@web/library/context";
import { fetchEntries } from "@web/library/documents";
import { MY_FILES, type SortOrder, sortEntries, withoutScheme } from "@web/library/files";
import { matches, type SmartFilter } from "@web/library/smartFilter";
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
    <nav aria-label="Folder" className="min-w-0 max-md:hidden">
      <ol className="flex flex-wrap items-center gap-x-1.5 text-xl">
        <li className="flex">
          <SourceBadge kind={source.kind} size="large" />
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
                className="font-semibold text-muted hover:underline"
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

/** Where the files of a source are and what the person may do there. */
const About: FC<{ source: SourceDto }> = ({ source }) => (
  <p className="flex flex-wrap items-center gap-x-3.5 gap-y-1 text-[13px] text-muted max-md:hidden">
    <StatePill source={source} hasIcon />
    {source.address && <span className="break-all">{withoutScheme(source.address)}</span>}
    {source.account && <span>Signed In as {source.account}</span>}
    <span>{source.isWritable ? "Read and Write" : "Read Only"}</span>
  </p>
);

const FolderContent: FC<{ source: SourceDto; path: string }> = ({ source, path }) => {
  const { revision, refresh, openDialog } = useLibrary();
  const [order, setOrder] = useState<SortOrder>("opened");
  const [kind, setKind] = useState<DocumentKindDto>();
  const [smart, setSmart] = useState<SmartFilter>();
  const { data, error } = useRemote(
    `${source.id}/${path}`,
    (signal) => fetchEntries({ sourceId: source.id, path }, signal),
    revision
  );
  const isShown = (candidate: DocumentKindDto | undefined) => !kind || candidate === kind;
  const entries = data?.filter((entry) =>
    // A filter is about files. Without one, folders lead on.
    smart
      ? !entry.isFolder && isShown(entry.kind) && matches(entry, smart)
      : entry.isFolder || isShown(entry.kind)
  );

  return (
    <div className="flex flex-col gap-4 max-md:gap-3">
      <PageTitle page={path.split("/").pop() || source.name} />
      <div className="flex flex-col gap-2.5 max-md:hidden">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <Breadcrumb source={source} path={path} />
          <ListTools order={order} onOrder={setOrder} />
        </div>
        <About source={source} />
      </div>
      <FilterBar
        kind={kind}
        onKind={setKind}
        smart={smart}
        onSmart={(filter) => {
          setSmart(filter);
          if (filter) {
            setKind(filter.kind);
          }
        }}
      />
      {source.id === MY_FILES && <WaitingFiles />}
      {source.id === MY_FILES && <ArrivedFiles />}
      {!!error && (
        <Notice
          tone="error"
          actions={
            <TroubleActions code={codeOf(error)}>
              <Button variant="secondary" onClick={refresh}>
                Try Again
              </Button>
            </TroubleActions>
          }
        >
          {describeError(error)}
        </Notice>
      )}
      {entries && entries.length > 0 && (
        <FileList label="Files" entries={sortEntries(entries, order)} order={order} />
      )}
      {entries?.length === 0 && (
        <EmptyState title={kind || smart ? "No Files Match" : "No Documents Here"}>
          {source.isWritable && !smart && (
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
