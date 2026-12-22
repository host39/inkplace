import type { PlaceDto, SourceDto } from "@inkspace/contracts";
import { describeError } from "@web/api/client";
import { fetchEntries } from "@web/api/routes/documents";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { SourceBadge } from "@web/components/Icon/SourceBadge";
import { useRemote } from "@web/hooks/useRemote";
import { useLibrary } from "@web/library/context";
import { canSaveIn, sameEntry } from "@web/library/files";
import { type FC, type ReactNode, useState } from "react";

type FolderPickerProps = {
  value: PlaceDto;
  onChange: (folder: PlaceDto) => void;
};

type FolderProps = FolderPickerProps & {
  place: PlaceDto;
  name: string;
  depth: number;
  icon: ReactNode;
  canWrite: boolean;
  /** Holds folders but takes no files itself. */
  isOnlyFolders?: boolean;
};

/** Whether `folder` is inside `place` or is `place`. */
function contains(place: PlaceDto, folder: PlaceDto): boolean {
  return (
    place.sourceId === folder.sourceId &&
    (place.path === "" || `${folder.path}/`.startsWith(`${place.path}/`))
  );
}

const Subfolders: FC<FolderPickerProps & { place: PlaceDto; depth: number }> = ({
  place,
  depth,
  ...picker
}) => {
  const { data, error } = useRemote(`${place.sourceId}/${place.path}`, (signal) =>
    fetchEntries(place, signal)
  );
  const indent = { paddingLeft: `${depth * 20 + 34}px` };
  if (error) {
    return (
      <p style={indent} className="py-1 text-xs text-danger">
        {describeError(error)}
      </p>
    );
  }
  if (!data) {
    return (
      <p style={indent} className="py-1 text-xs text-muted">
        Loading
      </p>
    );
  }
  return data
    .filter((entry) => entry.isFolder)
    .map((entry) => (
      <Folder
        key={entry.path}
        place={{ sourceId: entry.sourceId, path: entry.path }}
        name={entry.name}
        depth={depth}
        icon={<LineIcon name="folder" className="size-4" />}
        canWrite={entry.canWrite}
        {...picker}
      />
    ));
};

const Folder: FC<FolderProps> = ({
  place,
  name,
  depth,
  icon,
  canWrite,
  isOnlyFolders = false,
  value,
  onChange,
}) => {
  const [isOpen, setIsOpen] = useState(() => contains(place, value) && !sameEntry(place, value));
  const isChosen = sameEntry(place, value);
  const toggle = () => setIsOpen((open) => !open);
  return (
    <>
      <div
        style={{ paddingLeft: `${depth * 20}px` }}
        className={`flex items-center rounded-md ${
          isChosen ? "bg-accent-soft text-accent-ink" : "hover:bg-hover"
        }`}
      >
        <button
          type="button"
          aria-label={isOpen ? `Hide Folders in ${name}` : `Show Folders in ${name}`}
          aria-expanded={isOpen}
          className="flex size-9 items-center justify-center sm:size-7"
          onClick={toggle}
        >
          <LineIcon name={isOpen ? "chevronDown" : "chevronRight"} className="size-3.5" />
        </button>
        <button
          type="button"
          aria-pressed={isChosen}
          disabled={!canWrite}
          className="flex h-9 min-w-0 flex-1 items-center gap-2 pr-2 text-left text-[13px] font-medium sm:h-7"
          onClick={isOnlyFolders ? toggle : () => onChange(place)}
        >
          {icon}
          <span className="min-w-0 flex-1 truncate">{name}</span>
          {!canWrite && <span className="pill bg-hover text-muted">Read Only</span>}
        </button>
      </div>
      {isOpen && <Subfolders place={place} depth={depth + 1} value={value} onChange={onChange} />}
    </>
  );
};

/** A tree of the folders in every source that loads as people open it. */
export const FolderPicker: FC<FolderPickerProps> = (picker) => {
  const { sources } = useLibrary();
  return (
    <fieldset className="flex flex-col gap-1.5">
      <legend className="mb-1.5 text-xs font-medium text-muted">Save In</legend>
      <div className="max-h-56 overflow-y-auto rounded-md border border-line p-1">
        {sources.map((source: SourceDto) => (
          <Folder
            key={source.id}
            place={{ sourceId: source.id, path: "" }}
            name={source.name}
            depth={0}
            icon={<SourceBadge source={source} />}
            canWrite={source.isWritable}
            isOnlyFolders={source.isWritable && !canSaveIn(source, "")}
            {...picker}
          />
        ))}
      </div>
    </fieldset>
  );
};
