import type { EntryDto } from "@inkspace/contracts";
import { AccessPill } from "@web/components/Files/AccessPill";
import { EntryLink } from "@web/components/Files/EntryLink";
import { EntryMenu } from "@web/components/Files/EntryMenu";
import { KindPreview } from "@web/components/Files/KindPreview";
import { PlaceLabel } from "@web/components/Files/PlaceLabel";
import { EntryIcon } from "@web/components/Icon/EntryIcon";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { Notice } from "@web/components/Notice/Notice";
import { type Action, useAction } from "@web/hooks/useAction";
import { useLibrary } from "@web/library/context";
import {
  dateOf,
  entryKey,
  KIND_NAMES,
  parentPath,
  type SortOrder,
  sameEntry,
} from "@web/library/files";
import { formatDay, formatWhen, formatWhenShort } from "@web/library/format";
import { usePreferences } from "@web/preferences";
import type { FC, KeyboardEvent } from "react";

type FileListProps = {
  label: string;
  entries: EntryDto[];
  /** Decides which date the list shows. */
  order: SortOrder;
  /** Where each file is, for lists that mix folders. */
  showsPlace?: boolean;
};

type RowsProps = Required<FileListProps> & {
  action: Action;
  isSelected: (entry: EntryDto) => boolean;
};

const Table: FC<RowsProps> = ({ label, entries, order, showsPlace, action, isSelected }) => {
  const { details } = useLibrary();
  return (
    <table className="w-full table-fixed border-collapse max-sm:hidden" aria-label={label}>
      <thead>
        <tr className="border-b border-line">
          <th className="table-head">Name</th>
          <th className={`table-head ${details ? "w-[31%]" : "w-[28%]"}`}>
            {showsPlace ? "Location" : "Type"}
          </th>
          <th className={`table-head ${details ? "w-[140px]" : "w-[166px]"}`}>
            {order === "modified" ? "Last Modified" : "Last Opened"}
          </th>
          <th className={`table-head max-md:hidden ${details ? "w-[118px]" : "w-40"}`}>Access</th>
          <th className="table-head w-14">
            <span className="sr-only">Actions</span>
          </th>
        </tr>
      </thead>
      <tbody>
        {entries.map((entry) => {
          const date = dateOf(entry, order);
          return (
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
                {date ? formatWhen(date) : !entry.isFolder && "Never"}
              </td>
              <td className="table-cell max-md:hidden">
                <AccessPill entry={entry} />
              </td>
              <td className="table-cell">
                {!entry.isFolder && (
                  <EntryMenu entry={entry} action={action} showsFolder={showsPlace} />
                )}
              </td>
            </tr>
          );
        })}
      </tbody>
    </table>
  );
};

const PhoneRows: FC<RowsProps> = ({ label, entries, order, action }) => (
  <ul className="-mx-4 border-t border-line sm:hidden" aria-label={label}>
    {entries.map((entry) => {
      const date = dateOf(entry, order);
      return (
        <li
          key={entryKey(entry)}
          className="flex min-h-[60px] items-center gap-3 border-b border-line py-1 pr-1.5 pl-4"
        >
          <EntryIcon kind={entry.kind} className="size-7" />
          <div className="min-w-0 flex-1">
            <EntryLink entry={entry} className="block text-[15px]" />
            {!entry.isFolder && (
              <div className="text-xs text-muted">
                <PlaceLabel sourceId={entry.sourceId} path={parentPath(entry.path)} />
              </div>
            )}
          </div>
          <div className="flex shrink-0 flex-col items-end gap-0.5 text-xs text-muted">
            {date && formatWhenShort(date)}
            {!entry.isReachable && <span className="text-danger">Offline</span>}
            {entry.isReachable && !entry.canWrite && (
              <span role="img" aria-label="View Only">
                <LineIcon name="eye" className="size-3.5" />
              </span>
            )}
          </div>
          {entry.isFolder ? (
            <LineIcon name="chevronRight" className="mr-2 size-4 text-muted" />
          ) : (
            <EntryMenu entry={entry} action={action} showsFolder />
          )}
        </li>
      );
    })}
  </ul>
);

const Grid: FC<RowsProps> = ({ label, entries, order, showsPlace, action, isSelected }) => (
  <ul
    aria-label={label}
    className="grid grid-cols-2 gap-x-4 gap-y-5 pt-1 sm:grid-cols-[repeat(auto-fill,minmax(180px,1fr))] sm:gap-x-[26px]"
  >
    {entries.map((entry) => {
      const date = dateOf(entry, order) ?? entry.modifiedAt;
      return (
        <li key={entryKey(entry)} className="min-w-0">
          <KindPreview
            kind={entry.kind}
            className={`h-24 sm:h-[150px] ${isSelected(entry) ? "outline-2 outline-accent" : ""}`}
          />
          <div className="flex items-start gap-1 pt-1.5">
            <div className="min-w-0 flex-1">
              <div className="flex items-center gap-1.5">
                <EntryIcon kind={entry.kind} className="size-[18px]" />
                <EntryLink entry={entry} className="text-[13px]" />
              </div>
              <div className="mt-0.5 flex items-center gap-1.5 text-xs text-muted">
                {showsPlace && (
                  <span className="min-w-0">
                    <PlaceLabel sourceId={entry.sourceId} />
                  </span>
                )}
                {date && (
                  <span className="shrink-0">
                    {showsPlace && "· "}
                    {formatDay(date)}
                  </span>
                )}
                {!entry.isReachable && <span className="text-danger">Offline</span>}
              </div>
            </div>
            {!entry.isFolder && (
              <EntryMenu entry={entry} action={action} showsFolder={showsPlace} />
            )}
          </div>
        </li>
      );
    })}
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

export const FileList: FC<FileListProps> = ({ label, entries, order, showsPlace = false }) => {
  const { view } = usePreferences();
  const { details, showDetails } = useLibrary();
  const action = useAction();
  const isSelected = (entry: EntryDto) => !!details && sameEntry(details, entry);
  const rows: RowsProps = { label, entries, order, showsPlace, action, isSelected };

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
