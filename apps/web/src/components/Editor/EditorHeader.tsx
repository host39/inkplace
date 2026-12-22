import type { PlaceDto } from "@inkspace/contracts";
import Button from "@web/components/Button/Button";
import { PlaceLabel } from "@web/components/Files/PlaceLabel";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { AccountMenu } from "@web/components/Shell/AccountMenu";
import { useAction } from "@web/hooks/useAction";
import { useLibrary } from "@web/library/context";
import { downloadFile } from "@web/library/download";
import { fileName, parentPath } from "@web/library/files";
import path, { folderPath } from "@web/routes/path";
import type { FC, ReactNode } from "react";
import { Link } from "react-router-dom";

type EditorHeaderProps = {
  place: PlaceDto;
  /** How saving goes, in a word or two. */
  status?: ReactNode;
  /** Goes back to the files itself, after it saved the document. */
  onLeave?: () => void;
};

export const EditorHeader: FC<EditorHeaderProps> = ({ place, status, onLeave }) => {
  const { findSource } = useLibrary();
  const { isRunning, error, run } = useAction();
  const folder = { sourceId: place.sourceId, path: parentPath(place.path) };

  return (
    <header className="flex h-14 shrink-0 items-center gap-3 border-b border-line bg-surface px-3">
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
      <div className="min-w-0 flex-1">
        <div className="flex items-baseline gap-2.5">
          <h1 className="truncate text-[15px] font-semibold">{fileName(place.path)}</h1>
          {status && (
            <span role="status" className="shrink-0 text-xs text-muted max-sm:hidden">
              {status}
            </span>
          )}
        </div>
        <div className="flex gap-2.5 text-xs text-muted">
          <PlaceLabel {...folder} />
          {findSource(place.sourceId) && (
            <Link
              to={folderPath(folder)}
              className="shrink-0 font-medium text-accent-ink hover:underline max-sm:hidden"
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
        className="max-sm:px-2.5"
        disabled={isRunning}
        onClick={() => run(() => downloadFile(place))}
      >
        <LineIcon name="download" className="size-4" />
        <span className="max-sm:hidden">Download</span>
      </Button>
      <AccountMenu />
    </header>
  );
};
