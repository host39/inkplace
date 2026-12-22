import type { DocumentKindDto, DocumentsDto } from "@inkspace/contracts";
import { describeError } from "@web/api/client";
import Button from "@web/components/Button/Button";
import { UnsavedList } from "@web/components/Editor/UnsavedList";
import { ArrivedFiles } from "@web/components/Encryption/ArrivedFiles";
import { WaitingFiles } from "@web/components/Encryption/WaitingFiles";
import { FileList } from "@web/components/Files/FileList";
import { SourceBadge } from "@web/components/Icon/SourceBadge";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Chips } from "@web/components/Lists/Chips";
import { EmptyState } from "@web/components/Lists/EmptyState";
import { ListTools } from "@web/components/Lists/ListTools";
import { StartNew } from "@web/components/Lists/StartNew";
import { Notice } from "@web/components/Notice/Notice";
import { CreateButton } from "@web/components/Shell/CreateButton";
import { SourceTroubles } from "@web/components/Sources/SourceTroubles";
import { DefaultLoading } from "@web/components/Suspense/DefaultLoading";
import { useLibrary } from "@web/library/context";
import { MAX_DOCUMENTS } from "@web/library/documents";
import { KIND_NAMES, KINDS, type SortOrder, sortEntries } from "@web/library/files";
import { useDocuments } from "@web/library/useDocuments";
import { type FC, useState } from "react";
import { useSearchParams } from "react-router-dom";

type LibraryPageProps = {
  /** One kind of document. Without it this is the home page. */
  kind?: DocumentKindDto;
};

const Documents: FC<{ data: DocumentsDto; order: SortOrder; label: string }> = ({
  data,
  order,
  label,
}) => {
  const { openDialog } = useLibrary();
  if (data.documents.length === 0 && data.sources.some(({ code }) => code === "LOCKED")) {
    return null;
  }
  if (data.documents.length === 0) {
    return (
      <EmptyState title="No Files Yet">
        <Button onClick={() => openDialog({ type: "create", kind: "document" })}>Create</Button>
        <Button variant="secondary" onClick={() => openDialog({ type: "connect" })}>
          Add Source
        </Button>
      </EmptyState>
    );
  }
  return (
    <>
      <FileList label={label} entries={sortEntries(data.documents, order)} showsPlace />
      {data.documents.length >= MAX_DOCUMENTS && (
        <p className="text-xs text-muted">
          These are the {MAX_DOCUMENTS} newest files. Search finds older ones.
        </p>
      )}
    </>
  );
};

const LibraryPage: FC<LibraryPageProps> = ({ kind }) => {
  const { sources, refresh } = useLibrary();
  const [params, setParams] = useSearchParams();
  const [order, setOrder] = useState<SortOrder>("modified");
  const source = params.get("source") ?? undefined;
  const chosenKind = kind ?? KINDS.find((option) => option === params.get("kind"));
  const { data, error } = useDocuments({ kind: chosenKind, source });
  const title = kind ? KIND_NAMES[kind].many : "Recent";

  const choose = (name: string, value: string | undefined) => {
    const next = new URLSearchParams(params);
    if (value) {
      next.set(name, value);
    } else {
      next.delete(name);
    }
    setParams(next, { replace: true });
  };

  return (
    <div className="flex flex-col gap-4">
      <PageTitle page={kind && title} />
      {!kind && <StartNew />}
      {!kind && <UnsavedList />}
      <div className="flex items-center justify-between gap-3">
        <h1 className="page-heading">{title}</h1>
        <ListTools order={order} onOrder={setOrder} />
      </div>
      <div className="-mx-4 flex gap-3 overflow-x-auto px-4 max-sm:pb-1 md:mx-0 md:flex-wrap md:px-0">
        {!kind && (
          <Chips
            label="Type"
            hasAll
            value={chosenKind}
            options={KINDS.map((option) => ({ value: option, label: KIND_NAMES[option].many }))}
            onChange={(value) => choose("kind", value)}
          />
        )}
        {sources.length > 1 && (
          <Chips
            label="Source"
            hasAll={!!kind}
            value={source}
            options={sources.map((option) => ({
              value: option.id,
              label: (
                <>
                  <SourceBadge source={option} />
                  {option.name}
                </>
              ),
            }))}
            onChange={(value) => choose("source", value)}
          />
        )}
      </div>
      <WaitingFiles />
      <ArrivedFiles />
      {data && <SourceTroubles statuses={data.sources} onRetry={refresh} />}
      {!!error && (
        <Notice
          tone="error"
          actions={
            <Button variant="secondary" onClick={refresh}>
              Try Again
            </Button>
          }
        >
          {describeError(error)}
        </Notice>
      )}
      {data && <Documents data={data} order={order} label={title} />}
      {!data && !error && <DefaultLoading />}
      <CreateButton />
    </div>
  );
};

export default LibraryPage;
