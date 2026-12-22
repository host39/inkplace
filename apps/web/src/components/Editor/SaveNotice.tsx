import type { EditDto } from "@inkspace/contracts";
import Button from "@web/components/Button/Button";
import { UnsavedNotice } from "@web/components/Editor/UnsavedNotice";
import { PlaceLabel } from "@web/components/Files/PlaceLabel";
import { Notice } from "@web/components/Notice/Notice";
import type { FC } from "react";

type SaveNoticeProps = {
  edit: EditDto;
  onChange: (edit: EditDto) => void;
  onReopen: () => void;
};

/** What became of the changes when they are not simply in the file. */
export const SaveNotice: FC<SaveNoticeProps> = ({ edit, onChange, onReopen }) => {
  if (edit.unsaved) {
    return (
      <UnsavedNotice
        edit={edit}
        unsaved={edit.unsaved}
        shape="bar"
        onResolved={(next, choice) => (choice === "discard" ? onReopen() : onChange(next))}
      />
    );
  }
  if (!edit.isOpen) {
    return (
      <Notice
        tone="warning"
        shape="bar"
        actions={
          <Button variant="secondary" onClick={onReopen}>
            Open Again
          </Button>
        }
      >
        This page can no longer save the document.
      </Notice>
    );
  }
  return (
    edit.savedAs && (
      <Notice tone="info" shape="bar">
        <strong className="font-semibold">Your changes are in a copy, which is open now.</strong>
        <PlaceLabel {...edit.savedAs} />
      </Notice>
    )
  );
};
