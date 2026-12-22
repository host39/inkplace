import type { AccessNotice as Notices, OpenEditDto } from "@inkspace/contracts";
import Button from "@web/components/Button/Button";
import { Notice } from "@web/components/Notice/Notice";
import { useLibrary } from "@web/library/context";
import type { FC } from "react";

function explain(notice: Notices, lockedBy: string | undefined): string {
  switch (notice) {
    case "no_permission":
      return "You may read this file but not change it.";
    case "locked":
      return lockedBy ? `${lockedBy} is editing this file.` : "Someone else is editing this file.";
    case "format":
      return "The editor can show this format but not save it.";
    case "not_protected":
      return "This source cannot lock files. If someone else changes the file too, Inkspace asks you what to keep.";
  }
}

type AccessNoticeProps = {
  opened: OpenEditDto;
  onReopen: () => void;
};

/** Why a document is read only, or what to watch out for. */
export const AccessNotice: FC<AccessNoticeProps> = ({ opened, onReopen }) => {
  const { openDialog } = useLibrary();
  const { notice, access, lockedBy, edit } = opened;
  const isReadOnly = access === "view";
  if (!notice && !isReadOnly) {
    return null;
  }
  return (
    <Notice
      tone="info"
      shape="bar"
      icon={isReadOnly ? "eye" : "info"}
      actions={
        isReadOnly && (
          <>
            {notice === "locked" && (
              <Button variant="secondary" onClick={onReopen}>
                Try Again
              </Button>
            )}
            <Button
              variant="secondary"
              onClick={() => openDialog({ type: "copy", place: edit.place })}
            >
              Save a Copy
            </Button>
          </>
        )
      }
    >
      {isReadOnly && <strong className="font-semibold">View Only. </strong>}
      {notice && explain(notice, lockedBy)}
    </Notice>
  );
};
