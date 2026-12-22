import type { ConflictChoiceDto, EditDto, UnsavedDto } from "@inkspace/contracts";
import { resolveEdit } from "@web/api/routes/edits";
import Button from "@web/components/Button/Button";
import { Notice } from "@web/components/Notice/Notice";
import { useAction } from "@web/hooks/useAction";
import { useLibrary } from "@web/library/context";
import type { FC, ReactNode } from "react";

type UnsavedNoticeProps = {
  edit: EditDto;
  unsaved: UnsavedDto;
  /** After the person chose. A discarded edit is closed. */
  onResolved: (edit: EditDto, choice: ConflictChoiceDto) => void;
  shape?: "box" | "bar";
  /** Names the document where that is not clear. */
  children?: ReactNode;
};

/** The first two end by themselves, because Inkspace keeps trying. The others need a choice. */
const REASONS: Record<UnsavedDto["reason"], { text: string; isConflict: boolean }> = {
  unavailable: { text: "does not answer.", isConflict: false },
  locked: { text: "has locked this file.", isConflict: false },
  changed: { text: "has a newer version of this file.", isConflict: true },
  missing: { text: "no longer has this file.", isConflict: true },
  refused: { text: "refused to save this file.", isConflict: true },
};

/** Changes that have not reached their file, and what the person can do about it. */
export const UnsavedNotice: FC<UnsavedNoticeProps> = ({
  edit,
  unsaved,
  onResolved,
  shape,
  children,
}) => {
  const { findSource } = useLibrary();
  const { isRunning, error, run } = useAction();
  const { text, isConflict } = REASONS[unsaved.reason];
  const source = findSource(edit.place.sourceId)?.name ?? "The source";

  const choose = (choice: ConflictChoiceDto) =>
    run(async () => onResolved(await resolveEdit(edit.id, choice), choice));

  return (
    <Notice
      tone={isConflict ? "error" : "warning"}
      shape={shape}
      actions={
        isConflict && (
          <>
            <Button disabled={isRunning} onClick={() => choose("copy")}>
              Save Mine as a Copy
            </Button>
            <Button variant="secondary" disabled={isRunning} onClick={() => choose("overwrite")}>
              {unsaved.reason === "changed" ? "Replace With Mine" : "Save Here Anyway"}
            </Button>
            <Button variant="secondary" disabled={isRunning} onClick={() => choose("discard")}>
              Drop My Changes
            </Button>
          </>
        )
      }
    >
      {children}
      <p>
        <strong className="font-semibold">Your changes are not saved yet.</strong> {source} {text}{" "}
        {isConflict
          ? "Without a choice, your changes go to a copy soon after you close the document."
          : "Inkspace keeps your changes and saves them there later."}
      </p>
      {error && <p>{error}</p>}
    </Notice>
  );
};
