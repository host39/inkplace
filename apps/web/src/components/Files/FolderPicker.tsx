import type { PlaceDto, SourceDto } from "@inkspace/contracts";
import { describeError } from "@web/api/client";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { SourceBadge } from "@web/components/Icon/SourceBadge";
import { useRemote } from "@web/hooks/useRemote";
import { useLibrary } from "@web/library/context";
import { fetchEntries } from "@web/library/documents";
import { canSaveIn, describePlace, sameEntry } from "@web/library/files";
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
  const indent = { paddingLeft: `${depth * 22 + 10}px` };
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
        style={{ paddingLeft: `${depth * 22}px` }}
        className={`flex items-center rounded-md ${
          isChosen ? "bg-accent-soft text-accent-ink" : "hover:bg-hover"
        }`}
      >
        <button
          type="button"
          aria-pressed={isChosen}
          disabled={!canWrite}
          className={`flex h-10 min-w-0 items-center gap-2 pl-2.5 text-left text-[13px] sm:h-8 ${
            isChosen ? "font-semibold" : ""
          }`}
          onClick={isOnlyFolders ? toggle : () => onChange(place)}
        >
          {icon}
          <span className="min-w-0 truncate">{name}</span>
        </button>
        <button
          type="button"
          aria-label={isOpen ? `Hide Folders in ${name}` : `Show Folders in ${name}`}
          aria-expanded={isOpen}
          className="mr-auto flex size-10 shrink-0 items-center justify-center text-muted sm:size-8"
          onClick={toggle}
        >
          <LineIcon name={isOpen ? "chevronDown" : "chevronRight"} className="size-3.5" />
        </button>
        {!canWrite && <span className="pill mr-2 bg-hover text-muted">Read Only</span>}
      </div>
      {isOpen && <Subfolders place={place} depth={depth + 1} value={value} onChange={onChange} />}
    </>
  );
};

/**
 * A tree of the folders in every source that loads as people open it. On a phone it stays behind
 * the folder that is chosen until somebody wants another one.
 */
export const FolderPicker: FC<FolderPickerProps> = (picker) => {
  const { sources, findSource } = useLibrary();
  const [isExpanded, setIsExpanded] = useState(false);
  const chosen = findSource(picker.value.sourceId);
  return (
    <fieldset className="flex min-w-0 flex-col gap-1.5">
      <legend className="mb-1.5 text-xs font-medium text-muted">Save In</legend>
      <button
        type="button"
        aria-expanded={isExpanded}
        className="flex h-12 items-center gap-3 rounded-lg border border-line px-3 text-[15px] sm:hidden"
        onClick={() => setIsExpanded((current) => !current)}
      >
        {chosen && <SourceBadge kind={chosen.kind} size="large" />}
        <span className="min-w-0 flex-1 truncate text-left">
          {describePlace(chosen, picker.value.path)}
        </span>
        <LineIcon name={isExpanded ? "chevronDown" : "chevronRight"} className="size-4" />
      </button>
      <div
        className={`max-h-56 overflow-y-auto rounded-lg border border-line p-1.5 ${
          isExpanded ? "" : "max-sm:hidden"
        }`}
      >
        {sources.map((source: SourceDto) => (
          <Folder
            key={source.id}
            place={{ sourceId: source.id, path: "" }}
            name={source.name}
            depth={0}
            icon={<SourceBadge kind={source.kind} size="medium" />}
            canWrite={source.isWritable}
            isOnlyFolders={source.isWritable && !canSaveIn(source, "")}
            {...picker}
          />
        ))}
      </div>
    </fieldset>
  );
};
