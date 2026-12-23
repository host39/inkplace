import type { EditDto, OpenEditDto, PlaceDto } from "@inkspace/contracts";
import { ApiError, describeError } from "@web/api/client";
import { fetchEdit, openEdit } from "@web/api/routes/edits";
import { DialogHost } from "@web/components/Dialogs/DialogHost";
import { AccessNotice } from "@web/components/Editor/AccessNotice";
import { EditorFrame } from "@web/components/Editor/EditorFrame";
import { EditorHeader } from "@web/components/Editor/EditorHeader";
import { EncryptedDocument } from "@web/components/Editor/EncryptedDocument";
import { SaveNotice } from "@web/components/Editor/SaveNotice";
import { ErrorView } from "@web/components/Error/ErrorView";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { DefaultLoading } from "@web/components/Suspense/DefaultLoading";
import { useVault } from "@web/encryption/vault";
import { useRemote } from "@web/hooks/useRemote";
import { useLibrary } from "@web/library/context";
import { fileName, MY_FILES, sourceName } from "@web/library/files";
import { formatTime } from "@web/library/format";
import { log } from "@web/logging";
import NotFoundPage from "@web/routes/not-found/page";
import { readHash } from "@web/routes/path";
import { type FC, useEffect, useState } from "react";
import { useLocation } from "react-router-dom";

const CHECK_MS = 5000;

/** Asks how saving goes for as long as the document is on screen. */
function useEdit(opened: OpenEditDto): [EditDto, (edit: EditDto) => void] {
  const [edit, setEdit] = useState(opened.edit);
  const { id } = opened.edit;
  useEffect(() => {
    const controller = new AbortController();
    const timer = setInterval(() => {
      fetchEdit(id, controller.signal).then(setEdit, (error: unknown) => {
        if (controller.signal.aborted) {
          return;
        }
        log("warn", "web.editor.check.failed", { reason: String(error) });
        if (error instanceof ApiError && error.status === 404) {
          setEdit((current) => ({ ...current, isOpen: false }));
        }
      });
    }, CHECK_MS);
    return () => {
      clearInterval(timer);
      controller.abort();
    };
  }, [id]);
  return [edit, setEdit];
}

const OpenDocument: FC<{ opened: OpenEditDto; onReopen: () => void }> = ({ opened, onReopen }) => {
  const [edit, setEdit] = useEdit(opened);
  const place = edit.savedAs ?? edit.place;
  const isReadOnly = opened.access === "view";
  const { findSource } = useLibrary();
  const source = sourceName(findSource(place.sourceId));
  const describeSaving = () => {
    if (isReadOnly) {
      return "Opened Read Only";
    }
    if (edit.unsaved) {
      return "Not Saved Yet";
    }
    return edit.savedAt
      ? `Saved to ${source} at ${formatTime(edit.savedAt)}`
      : `Saves to ${source}`;
  };
  return (
    <>
      <EditorHeader
        place={place}
        status={describeSaving()}
        isSaved={!isReadOnly && !edit.unsaved && !!edit.savedAt}
      />
      <AccessNotice opened={opened} onReopen={onReopen} />
      {!isReadOnly && <SaveNotice edit={edit} onChange={setEdit} onReopen={onReopen} />}
      <EditorFrame opened={opened} title={`Editor for ${fileName(place.path)}`} />
    </>
  );
};

const EditorContent: FC<{ place: PlaceDto }> = ({ place }) => {
  const [attempt, setAttempt] = useState(0);
  const { data: opened, error } = useRemote(`${attempt}`, (signal) => openEdit(place, signal));
  const reopen = () => setAttempt((current) => current + 1);

  if (opened) {
    return <OpenDocument key={opened.edit.id} opened={opened} onReopen={reopen} />;
  }
  return (
    <>
      <EditorHeader place={place} />
      {error ? (
        <ErrorView title="Document Not Opened" onRetry={reopen}>
          {describeError(error)}
        </ErrorView>
      ) : (
        <DefaultLoading label="Opening" />
      )}
    </>
  );
};

const EditorPage: FC = () => {
  const params = readHash(useLocation().hash);
  const { lock } = useVault();
  const sourceId = params.get("source");
  const path = params.get("path");
  // Turning encryption off elsewhere must not close a document that is open here.
  const [wasEncrypted] = useState(lock !== "off");
  const isEncrypted = sourceId === MY_FILES && (wasEncrypted || lock !== "off");
  if (!sourceId || !path) {
    return <NotFoundPage />;
  }
  return (
    <main className="flex h-dvh flex-col bg-surface">
      <PageTitle page={fileName(path)} />
      {isEncrypted ? (
        <EncryptedDocument key={path} place={{ sourceId, path }} />
      ) : (
        <EditorContent key={`${sourceId}/${path}`} place={{ sourceId, path }} />
      )}
      <DialogHost />
    </main>
  );
};

export default EditorPage;
