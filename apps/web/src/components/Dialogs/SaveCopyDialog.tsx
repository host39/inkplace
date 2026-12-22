import type { EntryDto, PlaceDto } from "@inkspace/contracts";
import { fetchContent, storeDocument } from "@web/api/routes/documents";
import Button from "@web/components/Button/Button";
import { SavesTo } from "@web/components/Dialogs/SavesTo";
import { FolderPicker } from "@web/components/Files/FolderPicker";
import { PlaceLabel } from "@web/components/Files/PlaceLabel";
import { Field } from "@web/components/Form/Field";
import { Modal } from "@web/components/Modal/Modal";
import { Notice } from "@web/components/Notice/Notice";
import { useAction } from "@web/hooks/useAction";
import { useLibrary } from "@web/library/context";
import {
  canSaveIn,
  fileName,
  joinPath,
  nameProblem,
  parentPath,
  splitName,
} from "@web/library/files";
import { useDefaultFolder } from "@web/library/useFolder";
import { useOpenFile } from "@web/library/useOpenFile";
import { type FC, useState } from "react";

/** The folder of the file itself when the person can write there. */
function useCopyFolder(place: PlaceDto): PlaceDto {
  const { findSource } = useLibrary();
  const fallback = useDefaultFolder();
  const path = parentPath(place.path);
  return canSaveIn(findSource(place.sourceId), path)
    ? { sourceId: place.sourceId, path }
    : fallback;
}

export const SaveCopyDialog: FC<{ place: PlaceDto }> = ({ place }) => {
  const { openDialog, refresh } = useLibrary();
  const openFile = useOpenFile();
  const { stem, extension } = splitName(fileName(place.path));
  const [name, setName] = useState(`${stem} (Copy)`);
  const [folder, setFolder] = useState(useCopyFolder(place));
  const [problem, setProblem] = useState<string>();
  const [copy, setCopy] = useState<EntryDto>();
  const { isRunning, error, run } = useAction();
  const file = extension ? `${name.trim()}.${extension}` : name.trim();
  const close = () => openDialog(undefined);

  const submit = async () => {
    const found = nameProblem(name);
    setProblem(found);
    if (!found) {
      await run(async () => {
        const target = { sourceId: folder.sourceId, path: joinPath(folder.path, file) };
        setCopy(await storeDocument(target, await fetchContent(place)));
        refresh();
      });
    }
  };

  if (copy) {
    return (
      <Modal
        title="Copy Saved"
        onClose={close}
        footer={
          <>
            <Button variant="secondary" onClick={close}>
              Close
            </Button>
            <Button
              onClick={() => {
                close();
                openFile(copy);
              }}
            >
              Open Copy
            </Button>
          </>
        }
      >
        <div className="font-medium">
          <PlaceLabel sourceId={copy.sourceId} path={copy.path} />
        </div>
      </Modal>
    );
  }

  return (
    <Modal
      title="Save a Copy"
      onClose={close}
      onSubmit={submit}
      footer={
        <>
          <Button variant="secondary" onClick={close}>
            Cancel
          </Button>
          <Button type="submit" disabled={isRunning}>
            {isRunning ? "Saving" : "Save Copy"}
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-4">
        <Field
          label="Name"
          data-focus
          suffix={extension && `.${extension}`}
          value={name}
          onChange={(event) => setName(event.target.value)}
        />
        <FolderPicker value={folder} onChange={setFolder} />
        <SavesTo folder={folder} name={file} />
        {(problem ?? error) && <Notice tone="error">{problem ?? error}</Notice>}
      </div>
    </Modal>
  );
};
