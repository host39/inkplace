import type { DocumentKindDto } from "@inkspace/contracts";
import Button from "@web/components/Button/Button";
import { SavesTo } from "@web/components/Dialogs/SavesTo";
import { FolderPicker } from "@web/components/Files/FolderPicker";
import { Field } from "@web/components/Form/Field";
import { EntryIcon } from "@web/components/Icon/EntryIcon";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { Modal } from "@web/components/Modal/Modal";
import { Notice } from "@web/components/Notice/Notice";
import { useAction } from "@web/hooks/useAction";
import { useLibrary } from "@web/library/context";
import { storeDocument } from "@web/library/documents";
import { joinPath, KIND_NAMES, KINDS, nameProblem } from "@web/library/files";
import { useDefaultFolder } from "@web/library/useFolder";
import { editorPath } from "@web/routes/path";
import { type FC, useState } from "react";
import { useNavigate } from "react-router-dom";

export const CreateDialog: FC<{ initialKind: DocumentKindDto }> = ({ initialKind }) => {
  const { openDialog, refresh } = useLibrary();
  const navigate = useNavigate();
  const [kind, setKind] = useState(initialKind);
  const [name, setName] = useState("Untitled");
  const [folder, setFolder] = useState(useDefaultFolder());
  const [problem, setProblem] = useState<string>();
  const { isRunning, error, run } = useAction();
  const file = `${name.trim()}.${KIND_NAMES[kind].extension}`;

  const submit = async () => {
    const found = nameProblem(name);
    setProblem(found);
    if (found) {
      return;
    }
    const place = { sourceId: folder.sourceId, path: joinPath(folder.path, file) };
    if (await run(() => storeDocument(place, new Blob()))) {
      openDialog(undefined);
      refresh();
      navigate(editorPath(place));
    }
  };

  return (
    <Modal
      title="Create"
      onClose={() => openDialog(undefined)}
      onSubmit={submit}
      footer={
        <>
          <Button
            variant="secondary"
            className="max-sm:hidden"
            onClick={() => openDialog(undefined)}
          >
            Cancel
          </Button>
          <Button type="submit" disabled={isRunning}>
            Create {KIND_NAMES[kind].one}
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-4">
        <fieldset aria-label="Type" className="grid grid-cols-3 gap-2.5">
          {KINDS.map((option) => (
            <button
              key={option}
              type="button"
              aria-pressed={option === kind}
              className={`flex flex-col items-center gap-2 rounded-lg border-2 p-2.5 text-[13px] font-medium sm:items-start ${
                option === kind ? "border-accent bg-accent-soft" : "border-line hover:bg-hover"
              }`}
              onClick={() => setKind(option)}
            >
              <EntryIcon kind={option} className="size-6" />
              {KIND_NAMES[option].one}
            </button>
          ))}
        </fieldset>
        <Field
          label="Name"
          data-focus
          suffix={`.${KIND_NAMES[kind].extension}`}
          value={name}
          onFocus={(event) => event.target.select()}
          onChange={(event) => setName(event.target.value)}
        />
        <FolderPicker value={folder} onChange={setFolder} />
        <SavesTo folder={folder} name={file} />
        {(problem ?? error) && <Notice tone="error">{problem ?? error}</Notice>}
        <button
          type="button"
          className="flex items-center gap-2 text-[13px] font-medium text-accent-ink hover:underline max-sm:h-12 max-sm:gap-3 max-sm:rounded-lg max-sm:border max-sm:border-line max-sm:px-3 max-sm:text-[15px] max-sm:text-ink sm:self-start"
          onClick={() => openDialog({ type: "upload" })}
        >
          <LineIcon name="upload" className="size-4 max-sm:size-5" />
          Upload Files Instead
        </button>
      </div>
    </Modal>
  );
};
