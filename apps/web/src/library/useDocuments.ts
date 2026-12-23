import type { DocumentsDto, SearchResultsDto, SourceStatusDto } from "@inkspace/contracts";
import { type Remote, useRemote } from "@web/hooks/useRemote";
import { useLibrary } from "@web/library/context";
import {
  type DocumentsFilter,
  fetchDocuments,
  type SearchFilter,
  searchDocuments,
} from "@web/library/documents";
import { useEffect } from "react";

/** Passes on what an answer told about its sources. */
function useReport(statuses: SourceStatusDto[] | undefined): void {
  const { reportStatuses } = useLibrary();
  useEffect(() => {
    if (statuses) {
      reportStatuses(statuses);
    }
  }, [statuses, reportStatuses]);
}

/** Documents across sources. Without a filter nothing loads. */
export function useDocuments(filter: DocumentsFilter | undefined): Remote<DocumentsDto> {
  const remote = useRemote(
    filter && JSON.stringify(filter),
    (signal) => fetchDocuments(filter ?? {}, signal),
    useLibrary().revision
  );
  useReport(remote.data?.sources);
  return remote;
}

/** Files whose name or text has the words. Without a filter nothing loads. */
export function useSearch(filter: SearchFilter | undefined): Remote<SearchResultsDto> {
  const remote = useRemote(
    filter && JSON.stringify(filter),
    (signal) => searchDocuments(filter ?? { query: "" }, signal),
    useLibrary().revision
  );
  useReport(remote.data?.sources);
  return remote;
}
