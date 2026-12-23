import type { PlaceDto } from "@inkspace/contracts";
import Button from "@web/components/Button/Button";
import { SavesTo } from "@web/components/Dialogs/SavesTo";
import { FolderPicker } from "@web/components/Files/FolderPicker";
import { Field } from "@web/components/Form/Field";
import { Modal } from "@web/components/Modal/Modal";
import { Notice } from "@web/components/Notice/Notice";
import { useAction } from "@web/hooks/useAction";
import { useLibrary } from "@web/library/context";
import { fetchContent, storeDocument } from "@web/library/documents";
import {
  canSaveIn,
  fileName,
  joinPath,
  nameProblem,
  parentPath,
  sourceName,
  splitName,
} from "@web/library/files";
import { useDefaultFolder } from "@web/library/useFolder";
import { editorPath } from "@web/routes/path";
import { type FC, useState } from "react";
import { useNavigate } from "react-router-dom";

type SaveCopyDialogProps = {
  place: PlaceDto;
  /** Whether the copy starts in another folder, because the one of the file may be read only. */
  isElsewhere: boolean;
};

/** The folder of the file itself when the person can write there. */
function useCopyFolder({ place, isElsewhere }: SaveCopyDialogProps): PlaceDto {
  const { findSource } = useLibrary();
  const fallback = useDefaultFolder();
  const path = parentPath(place.path);
  return !isElsewhere && canSaveIn(findSource(place.sourceId), path)
    ? { sourceId: place.sourceId, path }
    : fallback;
}

export const SaveCopyDialog: FC<SaveCopyDialogProps> = ({ place, isElsewhere }) => {
  const { openDialog, refresh, findSource } = useLibrary();
  const navigate = useNavigate();
  const { stem, extension } = splitName(fileName(place.path));
  const [name, setName] = useState(`${stem} (My Copy)`);
  const [folder, setFolder] = useState(useCopyFolder({ place, isElsewhere }));
  const [problem, setProblem] = useState<string>();
  const { isRunning, error, run } = useAction();
  const file = extension ? `${name.trim()}.${extension}` : name.trim();
  const close = () => openDialog(undefined);

  const submit = async () => {
    const found = nameProblem(name);
    setProblem(found);
    if (!found) {
      await run(async () => {
        const target = { sourceId: folder.sourceId, path: joinPath(folder.path, file) };
        const copy = await storeDocument(target, await fetchContent(place));
        close();
        refresh();
        // Not in a new tab, because browsers block those once the click is over.
        navigate(editorPath(copy));
      });
    }
  };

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
            {isRunning ? "Saving" : "Save Copy and Open"}
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-4">
        <p>
          The original stays in {sourceName(findSource(place.sourceId))}, unchanged. The copy is a
          new file you can edit.
        </p>
        <Field
          label="Name"
          data-focus
          suffix={extension && `.${extension}`}
          value={name}
          onChange={(event) => setName(event.target.value)}
        />
        <FolderPicker value={folder} onChange={setFolder} />
        <SavesTo label="New file:" folder={folder} name={file} />
        {(problem ?? error) && <Notice tone="error">{problem ?? error}</Notice>}
      </div>
    </Modal>
  );
};
