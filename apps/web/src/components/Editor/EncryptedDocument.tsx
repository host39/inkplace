import type { DocumentKindDto, PlaceDto } from "@inkspace/contracts";
import { describeError } from "@web/api/client";
import Button from "@web/components/Button/Button";
import { EditorHeader } from "@web/components/Editor/EditorHeader";
import { UnlockForm } from "@web/components/Encryption/UnlockForm";
import { ErrorView } from "@web/components/Error/ErrorView";
import { Notice } from "@web/components/Notice/Notice";
import { DefaultLoading } from "@web/components/Suspense/DefaultLoading";
import { type Editor, startEditor } from "@web/encryption/editor";
import { findFile, type OwnFile, readFile } from "@web/encryption/files";
import { noteOpened } from "@web/encryption/opened";
import { useSaving } from "@web/encryption/useSaving";
import { useVault } from "@web/encryption/vault";
import { useAction } from "@web/hooks/useAction";
import { useRemote } from "@web/hooks/useRemote";
import { downloadFile, saveOnDevice } from "@web/library/download";
import { fileName, kindOf, MY_FILES, splitName } from "@web/library/files";
import { log } from "@web/logging";
import path, { editorPath } from "@web/routes/path";
import { useSession } from "@web/session/context";
import { type FC, useCallback, useEffect, useRef, useState } from "react";
import { useNavigate } from "react-router-dom";

/** What the editor in the browser can save as it was. It only shows other formats. */
const EDITABLE = ["docx", "xlsx", "pptx"];

const placeOf = (file: OwnFile): PlaceDto => ({ sourceId: MY_FILES, path: file.path });

const isDark = () =>
  document.documentElement.dataset.theme === "dark" ||
  (document.documentElement.dataset.theme === "system" &&
    matchMedia("(prefers-color-scheme: dark)").matches);

const NotOpened: FC<{ file: OwnFile; children: string }> = ({ file, children }) => {
  const { isRunning, error, run } = useAction();
  return (
    <ErrorView title="Document Not Opened">
      {error ?? children}
      <span className="mt-4 block">
        <Button disabled={isRunning} onClick={() => run(() => downloadFile(placeOf(file)))}>
          Download
        </Button>
      </span>
    </ErrorView>
  );
};

type OpenProps = {
  opened: { file: OwnFile; content: ArrayBuffer };
  kind: DocumentKindDto;
  editorUrl: string;
  onReopen: () => void;
};

const OpenDocument: FC<OpenProps> = ({ opened, kind, editorUrl, onReopen }) => {
  const { user } = useSession();
  const navigate = useNavigate();
  const frame = useRef<HTMLIFrameElement>(null);
  const editor = useRef<Editor>(undefined);
  const [state, setState] = useState<"opening" | "open" | "failed">("opening");
  const copying = useAction();
  const name = fileName(opened.file.path);
  const extension = splitName(name).extension.toLowerCase();
  const canEdit = EDITABLE.includes(extension);

  const read = useCallback(async () => {
    if (!editor.current) {
      throw new Error("web.editor.missing");
    }
    return editor.current.read();
  }, []);
  const saving = useSaving(opened.file, read);
  const { file, noteChange, hasChanges, isSaving, error, isConflict } = saving;

  // biome-ignore lint/correctness/useExhaustiveDependencies: a document is handed over once.
  useEffect(() => {
    if (!frame.current) {
      return;
    }
    const document = { name, extension, kind, content: opened.content, canEdit };
    editor.current = startEditor(
      frame.current,
      editorUrl,
      { ...document, isDark: isDark(), person: user.displayName },
      {
        onOpened: () => {
          setState("open");
          noteOpened(opened.file.id);
        },
        onChanged: () => canEdit && noteChange(),
        onFailed: (reason) => {
          log("warn", "web.editor.failed", { reason });
          setState((current) => (current === "opening" ? "failed" : current));
        },
      }
    );
    return () => editor.current?.close();
  }, []);

  // A copy has another name, and loading the page again has to open the copy.
  useEffect(() => {
    if (file.path !== opened.file.path) {
      history.replaceState(history.state, "", editorPath(placeOf(file)));
    }
  }, [file, opened.file.path]);

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && event.key === "s") {
        event.preventDefault();
        saving.save();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [saving]);

  if (state === "failed") {
    return (
      <>
        <EditorHeader place={placeOf(file)} />
        <NotOpened file={file}>
          The editor in your browser cannot open this document. Your file is unchanged.
        </NotOpened>
      </>
    );
  }

  const status = () => {
    if (!canEdit) {
      return "Opened Read Only";
    }
    if (isSaving) {
      return "Saving";
    }
    return hasChanges ? "Not Saved Yet" : "Encrypted and Saved";
  };

  return (
    <>
      <EditorHeader
        place={placeOf(file)}
        status={state === "open" && status()}
        isSaved={canEdit && !isSaving && !hasChanges}
        onLeave={async () => {
          if (!hasChanges || (await saving.save())) {
            navigate(path.home);
          }
        }}
      />
      {!canEdit && (
        <Notice tone="info" shape="bar" icon="eye">
          <strong className="font-semibold">View Only. </strong>
          Encrypted files of this type can only be read here.
        </Notice>
      )}
      {error && (
        <Notice
          tone="error"
          shape="bar"
          actions={
            <>
              {isConflict ? (
                <Button disabled={isSaving} onClick={saving.saveCopy}>
                  Save Mine as a Copy
                </Button>
              ) : (
                <Button disabled={isSaving} onClick={saving.save}>
                  Try Again
                </Button>
              )}
              <Button variant="secondary" disabled={isSaving} onClick={onReopen}>
                Drop My Changes
              </Button>
              <Button
                variant="secondary"
                disabled={copying.isRunning}
                onClick={() => copying.run(async () => saveOnDevice(await read(), name))}
              >
                Download Mine
              </Button>
            </>
          }
        >
          <strong className="font-semibold">Your changes are not saved yet. </strong>
          {error} The version from before is safe.
        </Notice>
      )}
      <div className="relative min-h-0 flex-1">
        {state === "opening" && (
          <div className="absolute inset-0 flex bg-surface">
            <DefaultLoading label="Opening" />
          </div>
        )}
        <iframe
          ref={frame}
          src={editorUrl}
          title={`Editor for ${name}`}
          sandbox="allow-scripts allow-same-origin allow-downloads"
          allow="clipboard-read; clipboard-write; fullscreen"
          className="size-full border-0"
        />
      </div>
    </>
  );
};

/** A document that only this browser can read. */
export const EncryptedDocument: FC<{ place: PlaceDto }> = ({ place }) => {
  const { lock, editorUrl } = useVault();
  const [attempt, setAttempt] = useState(0);
  const isOpen = lock === "open";
  const { data, error } = useRemote(isOpen ? `${attempt}` : undefined, async () => {
    const file = await findFile(place.path);
    return { file, content: await (await readFile(file)).arrayBuffer() };
  });
  // What is on screen stays there when another device changes the encryption.
  const shown = useRef(data);
  shown.current = data ?? (isOpen ? undefined : shown.current);
  const opened = shown.current;
  const kind = kindOf(fileName(place.path));
  const reopen = () => setAttempt((current) => current + 1);

  if (opened && kind && editorUrl) {
    return (
      <OpenDocument
        key={attempt}
        opened={opened}
        kind={kind}
        editorUrl={editorUrl}
        onReopen={reopen}
      />
    );
  }
  return (
    <>
      <EditorHeader place={place} />
      {!isOpen && (
        <div className="mx-auto w-full max-w-md p-5">
          <h2 className="mb-4 text-lg font-semibold">Unlock Inkspace Storage</h2>
          <UnlockForm />
        </div>
      )}
      {isOpen && !!error && (
        <ErrorView title="Document Not Opened" onRetry={reopen}>
          {describeError(error)}
        </ErrorView>
      )}
      {isOpen && opened && !editorUrl && (
        <NotOpened file={opened.file}>This server has no editor for encrypted documents.</NotOpened>
      )}
      {isOpen && !opened && !error && <DefaultLoading label="Opening" />}
    </>
  );
};
