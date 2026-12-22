import type { DocumentsDto } from "@inkspace/contracts";
import { type DocumentsFilter, fetchDocuments } from "@web/api/routes/documents";
import { type Remote, useRemote } from "@web/hooks/useRemote";
import { useLibrary } from "@web/library/context";
import { useEffect } from "react";

/** Documents across sources. Without a filter nothing loads. */
export function useDocuments(filter: DocumentsFilter | undefined): Remote<DocumentsDto> {
  const { revision, reportStatuses } = useLibrary();
  const remote = useRemote(
    filter && JSON.stringify(filter),
    (signal) => fetchDocuments(filter ?? {}, signal),
    revision
  );
  const statuses = remote.data?.sources;
  useEffect(() => {
    if (statuses) {
      reportStatuses(statuses);
    }
  }, [statuses, reportStatuses]);
  return remote;
}
