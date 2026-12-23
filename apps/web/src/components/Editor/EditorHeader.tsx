import type { PlaceDto } from "@inkspace/contracts";
import Button from "@web/components/Button/Button";
import { PlaceLabel } from "@web/components/Files/PlaceLabel";
import { EntryIcon } from "@web/components/Icon/EntryIcon";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { AccountMenu } from "@web/components/Shell/AccountMenu";
import { useAction } from "@web/hooks/useAction";
import { useLibrary } from "@web/library/context";
import { downloadFile } from "@web/library/download";
import { fileName, kindOf, parentPath, splitName } from "@web/library/files";
import path, { folderPath } from "@web/routes/path";
import type { FC, ReactNode } from "react";
import { Link } from "react-router-dom";

type EditorHeaderProps = {
  place: PlaceDto;
  /** How saving goes, in a word or two. */
  status?: ReactNode;
  /** Everything in the document is in its file. */
  isSaved?: boolean;
  /** Goes back to the files itself, after it saved the document. */
  onLeave?: () => void;
};

const Status: FC<Pick<EditorHeaderProps, "status" | "isSaved"> & { className: string }> = ({
  status,
  isSaved,
  className,
}) =>
  status && (
    <span role="status" className={`flex items-center gap-1 text-xs text-muted ${className}`}>
      {isSaved && <LineIcon name="check" className="size-3.5" />}
      {status}
    </span>
  );

export const EditorHeader: FC<EditorHeaderProps> = ({ place, status, isSaved, onLeave }) => {
  const { findSource } = useLibrary();
  const { isRunning, error, run } = useAction();
  const name = fileName(place.path);
  const folder = { sourceId: place.sourceId, path: parentPath(place.path) };

  return (
    <header className="flex h-[52px] shrink-0 items-center gap-2.5 border-b border-line bg-surface px-3 md:h-14">
      <Link
        to={path.home}
        aria-label="Back to Files"
        className="flex size-9 shrink-0 items-center justify-center rounded-md hover:bg-hover"
        onClick={(event) => {
          if (onLeave) {
            event.preventDefault();
            onLeave();
          }
        }}
      >
        <LineIcon name="back" />
      </Link>
      <EntryIcon kind={kindOf(name)} className="size-7" />
      <div className="min-w-0 flex-1">
        <div className="flex items-baseline gap-2.5">
          <h1 className="truncate text-[15px] font-semibold" title={name}>
            {splitName(name).stem}
          </h1>
          <Status status={status} isSaved={isSaved} className="shrink-0 max-md:hidden" />
        </div>
        <div className="flex items-center gap-2.5 text-xs text-muted">
          <Status status={status} isSaved={isSaved} className="truncate md:hidden" />
          <span className={`min-w-0 ${status ? "max-md:hidden" : ""}`}>
            <PlaceLabel {...place} />
          </span>
          {findSource(place.sourceId) && (
            <Link
              to={folderPath(folder)}
              className="shrink-0 font-medium text-accent-ink hover:underline max-md:hidden"
            >
              Show in Folder
            </Link>
          )}
        </div>
      </div>
      {error && <span className="text-xs text-danger max-sm:hidden">{error}</span>}
      <Button
        variant="secondary"
        aria-label="Download"
        title="Download"
        className="max-sm:border-transparent max-sm:px-2.5"
        disabled={isRunning}
        onClick={() => run(() => downloadFile(place))}
      >
        <LineIcon name="download" className="size-4" />
        <span className="max-sm:hidden">Download</span>
      </Button>
      <div className="max-sm:hidden">
        <AccountMenu isCompact />
      </div>
    </header>
  );
};
