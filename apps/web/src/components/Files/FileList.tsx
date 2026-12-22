import type { EntryDto } from "@inkspace/contracts";
import { AccessPill } from "@web/components/Files/AccessPill";
import { EntryLink } from "@web/components/Files/EntryLink";
import { EntryMenu } from "@web/components/Files/EntryMenu";
import { PlaceLabel } from "@web/components/Files/PlaceLabel";
import { EntryIcon } from "@web/components/Icon/EntryIcon";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { Notice } from "@web/components/Notice/Notice";
import { type Action, useAction } from "@web/hooks/useAction";
import { useLibrary } from "@web/library/context";
import { KIND_NAMES, parentPath, sameEntry } from "@web/library/files";
import { formatWhen } from "@web/library/format";
import { usePreferences } from "@web/preferences";
import type { FC, KeyboardEvent } from "react";

type FileListProps = {
  label: string;
  entries: EntryDto[];
  /** Where each file is, for lists that mix folders. */
  showsPlace?: boolean;
};

type RowsProps = Required<FileListProps> & {
  action: Action;
  isSelected: (entry: EntryDto) => boolean;
};

const entryKey = (entry: EntryDto) => `${entry.sourceId}/${entry.path}`;

const Table: FC<RowsProps> = ({ label, entries, showsPlace, action, isSelected }) => (
  <table className="w-full table-fixed border-collapse max-sm:hidden" aria-label={label}>
    <thead>
      <tr className="border-b border-line">
        <th className="table-head">Name</th>
        <th className="table-head w-[28%]">{showsPlace ? "Location" : "Type"}</th>
        <th className="table-head w-40">Modified</th>
        <th className="table-head w-28 max-md:hidden">Access</th>
        <th className="table-head w-14">
          <span className="sr-only">Actions</span>
        </th>
      </tr>
    </thead>
    <tbody>
      {entries.map((entry) => (
        <tr
          key={entryKey(entry)}
          className={`border-b border-line ${isSelected(entry) ? "bg-accent-soft" : "hover:bg-hover"}`}
        >
          <td className="table-cell">
            <span className="flex items-center gap-2.5">
              <EntryIcon kind={entry.kind} />
              <EntryLink entry={entry} />
            </span>
          </td>
          <td className="table-cell text-muted">
            {showsPlace ? (
              <PlaceLabel sourceId={entry.sourceId} path={parentPath(entry.path)} />
            ) : (
              (entry.kind && KIND_NAMES[entry.kind].one) || "Folder"
            )}
          </td>
          <td className="table-cell text-muted">
            {entry.modifiedAt && formatWhen(entry.modifiedAt)}
          </td>
          <td className="table-cell max-md:hidden">
            <AccessPill canWrite={entry.canWrite} />
          </td>
          <td className="table-cell">
            {!entry.isFolder && (
              <EntryMenu entry={entry} action={action} showsFolder={showsPlace} />
            )}
          </td>
        </tr>
      ))}
    </tbody>
  </table>
);

const PhoneRows: FC<RowsProps> = ({ label, entries, showsPlace, action }) => (
  <ul className="-mx-4 sm:hidden" aria-label={label}>
    {entries.map((entry) => (
      <li
        key={entryKey(entry)}
        className="flex min-h-[60px] items-center gap-3 border-b border-line py-1 pr-1.5 pl-4"
      >
        <EntryIcon kind={entry.kind} className="size-7" />
        <div className="min-w-0 flex-1">
          <EntryLink entry={entry} className="block text-[15px]" />
          <div className="flex items-center gap-2 text-xs text-muted">
            {showsPlace && <PlaceLabel sourceId={entry.sourceId} path={parentPath(entry.path)} />}
            {!showsPlace && entry.modifiedAt && formatWhen(entry.modifiedAt)}
          </div>
        </div>
        <div className="flex flex-col items-end gap-0.5 text-xs text-muted">
          {showsPlace && entry.modifiedAt && formatWhen(entry.modifiedAt)}
          {!entry.canWrite && (
            <span role="img" aria-label="View Only">
              <LineIcon name="eye" className="size-3.5" />
            </span>
          )}
        </div>
        {entry.isFolder ? (
          <LineIcon name="chevronRight" className="mr-2 size-4 text-muted" />
        ) : (
          <EntryMenu entry={entry} action={action} showsFolder={showsPlace} />
        )}
      </li>
    ))}
  </ul>
);

const Grid: FC<RowsProps> = ({ label, entries, showsPlace, action, isSelected }) => (
  <ul
    aria-label={label}
    className="grid grid-cols-2 gap-3 pt-3 sm:grid-cols-[repeat(auto-fill,minmax(190px,1fr))] sm:gap-4"
  >
    {entries.map((entry) => (
      <li
        key={entryKey(entry)}
        className={`flex flex-col rounded-lg border ${
          isSelected(entry) ? "border-accent bg-accent-soft" : "border-line hover:bg-hover"
        }`}
      >
        <div className="flex h-24 items-center justify-center rounded-t-lg bg-canvas sm:h-28">
          <EntryIcon kind={entry.kind} className="size-12" />
        </div>
        <div className="flex items-center gap-1 border-t border-line py-2 pr-1 pl-3">
          <div className="min-w-0 flex-1">
            <EntryLink entry={entry} className="block text-[13px]" />
            <div className="text-xs text-muted">
              {showsPlace ? (
                <PlaceLabel sourceId={entry.sourceId} path={parentPath(entry.path)} />
              ) : (
                entry.modifiedAt && formatWhen(entry.modifiedAt)
              )}
            </div>
          </div>
          {!entry.isFolder && <EntryMenu entry={entry} action={action} showsFolder={showsPlace} />}
        </div>
      </li>
    ))}
  </ul>
);

/** Moves between the names in a list. Hidden rows of another screen size take no part. */
function moveFocus(list: HTMLElement, step: number): void {
  const links = Array.from(list.querySelectorAll<HTMLElement>("[data-entry]")).filter(
    (link) => link.offsetParent !== null
  );
  const next = links.indexOf(document.activeElement as HTMLElement) + step;
  links[Math.min(Math.max(next, 0), links.length - 1)]?.focus();
}

export const FileList: FC<FileListProps> = ({ label, entries, showsPlace = false }) => {
  const { view } = usePreferences();
  const { details, showDetails } = useLibrary();
  const action = useAction();
  const isSelected = (entry: EntryDto) => !!details && sameEntry(details, entry);
  const rows: RowsProps = { label, entries, showsPlace, action, isSelected };

  const onKeyDown = (event: KeyboardEvent<HTMLElement>) => {
    const step = { ArrowDown: 1, ArrowUp: -1, ArrowRight: 1, ArrowLeft: -1 }[event.key];
    const isSideways = event.key === "ArrowLeft" || event.key === "ArrowRight";
    if (step && !(isSideways && view === "list")) {
      event.preventDefault();
      moveFocus(event.currentTarget, step);
    }
    const focused = document.activeElement;
    if (event.key === "i" && focused instanceof HTMLElement && focused.dataset.entry) {
      const entry = entries.find((candidate) => entryKey(candidate) === focused.dataset.entry);
      if (entry && !entry.isFolder) {
        showDetails(entry);
      }
    }
  };

  return (
    // biome-ignore lint/a11y/noStaticElementInteractions: arrow keys move between the links inside.
    <div data-files onKeyDown={onKeyDown}>
      {action.error && (
        <div className="py-2">
          <Notice tone="error">{action.error}</Notice>
        </div>
      )}
      {view === "grid" ? (
        <Grid {...rows} />
      ) : (
        <>
          <Table {...rows} />
          <PhoneRows {...rows} />
        </>
      )}
    </div>
  );
};
