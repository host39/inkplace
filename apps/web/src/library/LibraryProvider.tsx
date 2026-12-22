import type { EntryDto, SourceStatusDto } from "@inkspace/contracts";
import { describeError } from "@web/api/client";
import { fetchSources } from "@web/api/routes/documents";
import { ErrorView } from "@web/components/Error/ErrorView";
import { DefaultLoading } from "@web/components/Suspense/DefaultLoading";
import { useUpkeep } from "@web/encryption/useUpkeep";
import { useRemote } from "@web/hooks/useRemote";
import { type Dialog, type Library, LibraryContext } from "@web/library/context";
import { type FC, type ReactNode, useCallback, useEffect, useMemo, useRef, useState } from "react";

/** How old the lists are before coming back to the tab loads them again. */
const STALE_AFTER = 30_000;

export const LibraryProvider: FC<{ children: ReactNode }> = ({ children }) => {
  const [revision, setRevision] = useState(0);
  const [troubles, setTroubles] = useState<ReadonlyMap<string, SourceStatusDto>>(new Map());
  const [dialog, openDialog] = useState<Dialog>();
  const [details, showDetails] = useState<EntryDto>();
  const refreshedAt = useRef(Date.now());
  const { data: sources, error, reload } = useRemote("sources", fetchSources, revision);

  const refresh = useCallback(() => {
    refreshedAt.current = Date.now();
    setRevision((current) => current + 1);
  }, []);

  const reportStatuses = useCallback((statuses: SourceStatusDto[]) => {
    setTroubles((current) => {
      const next = new Map(current);
      for (const status of statuses) {
        if (status.error) {
          next.set(status.source.id, status);
        } else {
          next.delete(status.source.id);
        }
      }
      return next;
    });
  }, []);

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
        reportStatuses,
        revision,
        refresh,
        dialog,
        openDialog,
        details,
        showDetails,
      },
    [sources, troubles, reportStatuses, revision, refresh, dialog, details]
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
