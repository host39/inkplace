import Button from "@web/components/Button/Button";
import { AccessPill } from "@web/components/Files/AccessPill";
import { KindPreview } from "@web/components/Files/KindPreview";
import { EntryIcon } from "@web/components/Icon/EntryIcon";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { SourceBadge } from "@web/components/Icon/SourceBadge";
import { SheetHandle } from "@web/components/Modal/SheetHandle";
import { useLibrary } from "@web/library/context";
import { describeFormat, KIND_NAMES, parentPath, sourceName, splitName } from "@web/library/files";
import { formatSize, formatWhen } from "@web/library/format";
import { useOpenFile } from "@web/library/useOpenFile";
import { folderPath } from "@web/routes/path";
import { type FC, type ReactNode, useEffect, useRef } from "react";
import { useNavigate } from "react-router-dom";

const Row: FC<{ label: string; children: ReactNode }> = ({ label, children }) => (
  <div className="flex gap-3 border-b border-line py-2.5 text-[13px] max-lg:justify-between max-lg:text-sm">
    <dt className="w-[94px] shrink-0 text-muted">{label}</dt>
    <dd className="min-w-0 break-words lg:flex-1">{children}</dd>
  </div>
);

/** Beside the list on large screens, over the bottom of it on a phone. */
export const DetailsPanel: FC = () => {
  const { details: entry, showDetails, findSource } = useLibrary();
  const openFile = useOpenFile();
  const navigate = useNavigate();
  const panel = useRef<HTMLElement>(null);
  const key = entry && `${entry.sourceId}/${entry.path}`;

  // biome-ignore lint/correctness/useExhaustiveDependencies: another file is another reason to look.
  useEffect(() => {
    panel.current?.focus();
  }, [key]);

  if (!entry) {
    return null;
  }
  const { stem } = splitName(entry.name);
  const source = findSource(entry.sourceId);
  const close = () => showDetails(undefined);
  const folder = { sourceId: entry.sourceId, path: parentPath(entry.path) };

  return (
    <>
      <button
        type="button"
        aria-label="Close Details"
        tabIndex={-1}
        className="fixed inset-0 z-20 bg-[rgb(20_22_30/0.45)] lg:hidden"
        onClick={close}
      />
      <aside
        ref={panel}
        tabIndex={-1}
        aria-label={`Details of ${entry.name}`}
        onKeyDown={(event) => event.key === "Escape" && close()}
        className="flex w-[340px] shrink-0 flex-col overflow-y-auto border-l border-line p-5 outline-none max-lg:fixed max-lg:inset-x-0 max-lg:bottom-0 max-lg:z-20 max-lg:max-h-[88dvh] max-lg:w-auto max-lg:rounded-t-2xl max-lg:border-0 max-lg:bg-surface max-lg:pb-[calc(20px_+_env(safe-area-inset-bottom))]"
      >
        <SheetHandle className="lg:hidden" />
        <div className="mb-3 flex items-center justify-between max-lg:hidden">
          <h2 className="text-[15px] font-semibold">Details</h2>
          <Button variant="icon" aria-label="Close Details" onClick={close}>
            <LineIcon name="close" />
          </Button>
        </div>
        <KindPreview kind={entry.kind} className="mb-4 h-[170px] shrink-0 max-lg:hidden" />
        <div className="mb-3 flex items-center gap-2.5">
          <EntryIcon kind={entry.kind} className="size-6 max-lg:size-9" />
          <span className="min-w-0 text-[15px] font-semibold break-words max-lg:text-lg">
            {stem}
          </span>
        </div>
        <dl className="border-t border-line">
          <Row label="Source">
            <span className="flex min-w-0 items-center gap-1.5">
              {source && <SourceBadge kind={source.kind} />}
              {sourceName(source)}
            </span>
          </Row>
          <Row label="Location">
            <span className="font-mono text-xs">{entry.path}</span>
          </Row>
          <Row label="Access">
            <AccessPill entry={entry} />
          </Row>
          {entry.kind && <Row label="Opens In">{KIND_NAMES[entry.kind].one} Editor</Row>}
          {entry.modifiedAt && (
            <Row label="Last Saved">
              {formatWhen(entry.modifiedAt)}, to {sourceName(source)}
            </Row>
          )}
          <Row label="Size">{formatSize(entry.size)}</Row>
          <Row label="Format">{describeFormat(entry.name)}</Row>
        </dl>
        <div className="mt-4 flex gap-2 *:flex-1 max-lg:flex-row-reverse">
          <Button disabled={!entry.isReachable} onClick={() => openFile(entry)}>
            Open
          </Button>
          {source && (
            <Button
              variant="secondary"
              onClick={() => {
                close();
                navigate(folderPath(folder));
              }}
            >
              <LineIcon name="folder" className="size-4 max-sm:hidden" />
              Show in Folder
            </Button>
          )}
        </div>
      </aside>
    </>
  );
};
