import { describeError } from "@web/api/client";
import { storeDocument } from "@web/api/routes/documents";
import Button from "@web/components/Button/Button";
import { FolderPicker } from "@web/components/Files/FolderPicker";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { Modal } from "@web/components/Modal/Modal";
import { useLibrary } from "@web/library/context";
import { ACCEPTED_FILES, joinPath } from "@web/library/files";
import { formatSize } from "@web/library/format";
import { useDefaultFolder } from "@web/library/useFolder";
import { type FC, useState } from "react";

type Upload = {
  file: File;
  state: "waiting" | "running" | "done";
  error?: string;
};

export const UploadDialog: FC = () => {
  const { openDialog, refresh } = useLibrary();
  const [folder, setFolder] = useState(useDefaultFolder());
  const [uploads, setUploads] = useState<Upload[]>([]);
  const [isRunning, setIsRunning] = useState(false);
  const left = uploads.filter((upload) => upload.state !== "done");

  const update = (file: File, change: Partial<Upload>) =>
    setUploads((all) =>
      all.map((upload) => (upload.file === file ? { ...upload, ...change } : upload))
    );

  const uploadFiles = async () => {
    setIsRunning(true);
    let failed = false;
    // One after the other, so a large pile does not starve the rest of the app.
    for (const { file } of left) {
      update(file, { state: "running", error: undefined });
      try {
        const path = joinPath(folder.path, file.name);
        await storeDocument({ sourceId: folder.sourceId, path }, file);
        update(file, { state: "done" });
      } catch (error) {
        failed = true;
        update(file, { state: "waiting", error: describeError(error) });
      }
    }
    setIsRunning(false);
    refresh();
    if (!failed) {
      openDialog(undefined);
    }
  };

  return (
    <Modal
      title="Upload Files"
      onClose={() => openDialog(undefined)}
      onSubmit={uploadFiles}
      footer={
        <>
          <Button variant="secondary" onClick={() => openDialog(undefined)}>
            Close
          </Button>
          <Button type="submit" disabled={isRunning || left.length === 0}>
            {isRunning ? "Uploading" : "Upload"}
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-4">
        <label className="flex cursor-pointer flex-col items-center gap-2 rounded-lg border border-dashed border-line p-6 font-medium focus-within:outline-2 focus-within:outline-accent hover:bg-hover">
          <LineIcon name="upload" className="size-6 text-muted" />
          Choose Files
          <input
            type="file"
            multiple
            accept={ACCEPTED_FILES}
            className="sr-only"
            disabled={isRunning}
            onChange={(event) => {
              const files = Array.from(event.target.files ?? []);
              setUploads(files.map((file) => ({ file, state: "waiting" })));
            }}
          />
        </label>
        {uploads.length > 0 && (
          <ul aria-label="Files to Upload" className="text-[13px]">
            {uploads.map(({ file, state, error }) => (
              <li key={file.name} className="border-b border-line py-2">
                <div className="flex justify-between gap-3">
                  <span className="truncate font-medium">{file.name}</span>
                  <span className="shrink-0 text-muted">
                    {state === "waiting" && formatSize(file.size)}
                    {state === "running" && "Uploading"}
                    {state === "done" && "Done"}
                  </span>
                </div>
                {error && <p className="text-danger">{error}</p>}
              </li>
            ))}
          </ul>
        )}
        <FolderPicker value={folder} onChange={setFolder} />
      </div>
    </Modal>
  );
};
