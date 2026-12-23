import type { EntryDto, SourceCheckDto, SourceStatusDto } from "@inkspace/contracts";
import { describeError } from "@web/api/client";
import { fetchAssistant } from "@web/api/routes/assistant";
import { fetchSources } from "@web/api/routes/documents";
import { ErrorView } from "@web/components/Error/ErrorView";
import { DefaultLoading } from "@web/components/Suspense/DefaultLoading";
import { useUpkeep } from "@web/encryption/useUpkeep";
import { useRemote } from "@web/hooks/useRemote";
import { type Dialog, type Library, LibraryContext, type Trouble } from "@web/library/context";
import { fetchChecks } from "@web/library/documents";
import { arrangeSources } from "@web/library/files";
import { type FC, type ReactNode, useCallback, useEffect, useMemo, useRef, useState } from "react";

/** How old the lists are before coming back to the tab loads them again. */
const STALE_AFTER = 30_000;

/** A list that has just loaded knows more about a source than the last check does. */
function findTroubles(
  checks: ReadonlyMap<string, SourceCheckDto>,
  statuses: ReadonlyMap<string, SourceStatusDto>
): Map<string, Trouble> {
  const troubles = new Map<string, Trouble>();
  for (const [id, { error, code }] of [...checks, ...statuses]) {
    if (error) {
      troubles.set(id, { error, code });
    } else {
      troubles.delete(id);
    }
  }
  return troubles;
}

export const LibraryProvider: FC<{ children: ReactNode }> = ({ children }) => {
  const [revision, setRevision] = useState(0);
  const [statuses, setStatuses] = useState<ReadonlyMap<string, SourceStatusDto>>(new Map());
  const [forced, setForced] = useState<{ revision: number; checks: SourceCheckDto[] }>();
  const [dialog, openDialog] = useState<Dialog>();
  const [details, showDetails] = useState<EntryDto>();
  const refreshedAt = useRef(Date.now());
  const {
    data: sources,
    error,
    reload,
  } = useRemote("sources", async (signal) => arrangeSources(await fetchSources(signal)), revision);
  const { data: checked } = useRemote("checks", fetchChecks, revision);
  const { data: assistant } = useRemote("assistant", fetchAssistant);
  const latest = forced?.revision === revision ? forced.checks : checked;
  const checks = useMemo(
    () => new Map(latest?.map((check) => [check.sourceId, check] as const)),
    [latest]
  );
  const troubles = useMemo(() => findTroubles(checks, statuses), [checks, statuses]);

  const refresh = useCallback(() => {
    refreshedAt.current = Date.now();
    setRevision((current) => current + 1);
  }, []);

  const reportStatuses = useCallback((reported: SourceStatusDto[]) => {
    setStatuses(
      (current) =>
        new Map([...current, ...reported.map((status) => [status.source.id, status] as const)])
    );
  }, []);

  const checkAll = useCallback(async () => {
    const found = await fetchChecks(undefined, true);
    refreshedAt.current = Date.now();
    setStatuses(new Map());
    setForced({ revision: revision + 1, checks: found });
    setRevision(revision + 1);
  }, [revision]);

  useUpkeep(revision, refresh);

  // Editors open in tabs of their own, and what they saved belongs on top of the list.
  useEffect(() => {
    const onVisible = () => {
      const age = Date.now() - refreshedAt.current;
      if (document.visibilityState === "visible" && age > STALE_AFTER) {
        refresh();
      }
    };
    document.addEventListener("visibilitychange", onVisible);
    return () => document.removeEventListener("visibilitychange", onVisible);
  }, [refresh]);

  const library = useMemo<Library | undefined>(
    () =>
      sources && {
        sources,
        findSource: (id) => sources.find((source) => source.id === id),
        troubles,
        checks,
        checkAll,
        assistant: assistant?.isAvailable ? assistant : undefined,
        reportStatuses,
        revision,
        refresh,
        dialog,
        openDialog,
        details,
        showDetails,
      },
    [
      sources,
      troubles,
      checks,
      checkAll,
      assistant,
      reportStatuses,
      revision,
      refresh,
      dialog,
      details,
    ]
  );

  if (!library) {
    return (
      <div className="flex min-h-dvh">
        {error ? (
          <ErrorView onRetry={reload}>{describeError(error)}</ErrorView>
        ) : (
          <DefaultLoading />
        )}
      </div>
    );
  }
  return <LibraryContext value={library}>{children}</LibraryContext>;
};
