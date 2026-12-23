import type { DocumentKindDto, EntryDto, SourceStatusDto } from "@inkspace/contracts";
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
import { Divider, FilterBar } from "@web/components/Lists/FilterBar";
import { ListTools } from "@web/components/Lists/ListTools";
import { StartNew } from "@web/components/Lists/StartNew";
import { Notice } from "@web/components/Notice/Notice";
import { CreateButton } from "@web/components/Shell/CreateButton";
import { SourceTroubles } from "@web/components/Sources/SourceTroubles";
import { DefaultLoading } from "@web/components/Suspense/DefaultLoading";
import type { Remote } from "@web/hooks/useRemote";
import { useLibrary } from "@web/library/context";
import { MAX_DOCUMENTS } from "@web/library/documents";
import {
  groupSources,
  KIND_NAMES,
  KINDS,
  type SortOrder,
  type SourceGroup,
  sortEntries,
} from "@web/library/files";
import { isBetween, type SmartFilter } from "@web/library/smartFilter";
import { useDocuments, useSearch } from "@web/library/useDocuments";
import { usePreferences } from "@web/preferences";
import path, { KIND_PATHS } from "@web/routes/path";
import { type FC, useState } from "react";
import { useLocation, useNavigate, useSearchParams } from "react-router-dom";

type LibraryPageProps = {
  /** One kind of document. Without it this is the home page. */
  kind?: DocumentKindDto;
};

type Found = { entries: EntryDto[]; sources: SourceStatusDto[] };

/** The files of a list. Words of the assistant also match what the files say. */
function useFiles(
  kind: DocumentKindDto | undefined,
  group: SourceGroup | undefined,
  smart: SmartFilter | undefined
): Pick<Remote<Found>, "data" | "error"> {
  const sources = group?.sources.map(({ id }) => id);
  const { words = "", changedAfter, changedBefore } = smart ?? {};
  const listed = useDocuments(words ? undefined : { kind, sources });
  const found = useSearch(
    words ? { kind, sources, query: words, changedAfter, changedBefore } : undefined
  );
  if (words) {
    const { data, error } = found;
    return {
      data: data && { entries: data.hits.map(({ entry }) => entry), sources: data.sources },
      error,
    };
  }
  const { data, error } = listed;
  const entries = data?.documents.filter((entry) => !smart || isBetween(entry.modifiedAt, smart));
  return { data: data && { entries: entries ?? [], sources: data.sources }, error };
}

type DocumentsProps = {
  data: Found;
  order: SortOrder;
  label: string;
  isFiltered: boolean;
};

const Documents: FC<DocumentsProps> = ({ data, order, label, isFiltered }) => {
  const { openDialog } = useLibrary();
  const { showsUnreachable } = usePreferences();
  const entries = data.entries.filter((entry) => showsUnreachable || entry.isReachable);
  if (entries.length === 0 && data.sources.some(({ code }) => code === "LOCKED")) {
    return null;
  }
  if (entries.length === 0 && isFiltered) {
    return <EmptyState title="No Files Match" />;
  }
  if (entries.length === 0) {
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
      <FileList label={label} entries={sortEntries(entries, order)} order={order} showsPlace />
      {entries.length >= MAX_DOCUMENTS && (
        <p className="text-xs text-muted">
          These are the {MAX_DOCUMENTS} latest files. Search finds older ones.
        </p>
      )}
    </>
  );
};

const LibraryPage: FC<LibraryPageProps> = ({ kind }) => {
  const { sources, refresh, details } = useLibrary();
  const navigate = useNavigate();
  const [params, setParams] = useSearchParams();
  const [order, setOrder] = useState<SortOrder>("opened");
  // The state of a page in the history stays in the browser, unlike its address.
  const { pathname, state } = useLocation();
  const smart: SmartFilter | undefined = state?.smart;
  const groups = groupSources(sources);
  const chosenGroup = groups.find(({ id }) => id === params.get("source"));
  const chosenKind = kind ?? KINDS.find((option) => option === params.get("kind"));
  const { data, error } = useFiles(chosenKind, chosenGroup, smart);
  const title = kind ? KIND_NAMES[kind].many : "Recent";

  const choose = (changes: Record<string, string | undefined>) => {
    const next = new URLSearchParams(params);
    for (const [name, value] of Object.entries(changes)) {
      if (value) {
        next.set(name, value);
      } else {
        next.delete(name);
      }
    }
    return next;
  };

  const showKind = (next: DocumentKindDto | undefined) => {
    if (kind) {
      navigate({ pathname: next ? KIND_PATHS[next] : path.home, search: `${params}` }, { state });
    } else {
      setParams(choose({ kind: next }), { replace: true, state });
    }
  };

  const applySmart = (filter: SmartFilter | undefined) => {
    const group = groups.find((option) => option.sources.some(({ id }) => id === filter?.sourceId));
    const search = filter ? choose({ source: group?.id, kind: filter.kind }) : params;
    const page = kind && filter?.kind ? KIND_PATHS[filter.kind] : pathname;
    navigate({ pathname: page, search: `${search}` }, { replace: true, state: { smart: filter } });
  };

  return (
    <div className="flex flex-col gap-4 max-md:gap-3">
      <PageTitle page={kind && title} />
      {!kind && !details && <StartNew />}
      {!kind && <UnsavedList />}
      <WaitingFiles />
      <ArrivedFiles />
      {data && <SourceTroubles statuses={data.sources} onRetry={refresh} />}
      <div className="flex items-center justify-between gap-3">
        <h1 className="page-heading max-md:text-base">{title}</h1>
        <ListTools order={order} onOrder={setOrder} />
      </div>
      <FilterBar kind={chosenKind} onKind={showKind} smart={smart} onSmart={applySmart}>
        {groups.length > 1 && !details && (
          <>
            <Divider />
            <Chips
              label="Source"
              value={chosenGroup?.id}
              options={groups.map((group) => ({
                value: group.id,
                label: (
                  <>
                    <SourceBadge kind={group.sources[0]?.kind ?? "folder"} />
                    {group.name}
                  </>
                ),
              }))}
              onChange={(source) => setParams(choose({ source }), { replace: true, state })}
            />
          </>
        )}
      </FilterBar>
      <div className="flex flex-col gap-4">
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
        {data && (
          <Documents
            data={data}
            order={order}
            label={title}
            isFiltered={!!(smart || chosenGroup || (chosenKind && !kind))}
          />
        )}
        {!data && !error && <DefaultLoading />}
      </div>
      <CreateButton />
    </div>
  );
};

export default LibraryPage;
