import Button from "@web/components/Button/Button";
import { AccessPill } from "@web/components/Files/AccessPill";
import { PlaceLabel } from "@web/components/Files/PlaceLabel";
import { EntryIcon } from "@web/components/Icon/EntryIcon";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { useLibrary } from "@web/library/context";
import { KIND_NAMES, parentPath, splitName } from "@web/library/files";
import { formatSize, formatWhen } from "@web/library/format";
import { useOpenFile } from "@web/library/useOpenFile";
import { folderPath } from "@web/routes/path";
import { type FC, type ReactNode, useEffect, useRef } from "react";
import { useNavigate } from "react-router-dom";

const Row: FC<{ label: string; children: ReactNode }> = ({ label, children }) => (
  <div className="flex gap-3 border-b border-line py-2.5 text-[13px]">
    <dt className="w-20 shrink-0 text-muted">{label}</dt>
    <dd className="min-w-0 flex-1 break-words">{children}</dd>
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
  const { stem, extension } = splitName(entry.name);
  const close = () => showDetails(undefined);
  const folder = { sourceId: entry.sourceId, path: parentPath(entry.path) };

  return (
    <aside
      ref={panel}
      tabIndex={-1}
      aria-label={`Details of ${entry.name}`}
      onKeyDown={(event) => event.key === "Escape" && close()}
      className="flex w-80 shrink-0 flex-col overflow-y-auto border-l border-line p-5 outline-none max-lg:fixed max-lg:inset-x-0 max-lg:bottom-0 max-lg:z-20 max-lg:max-h-[80dvh] max-lg:w-auto max-lg:rounded-t-xl max-lg:border max-lg:bg-surface max-lg:shadow-[0_-8px_28px_rgb(0_0_0/0.18)]"
    >
      <div className="mb-3 flex items-center justify-between">
        <h2 className="text-[15px] font-semibold">Details</h2>
        <Button variant="icon" aria-label="Close Details" onClick={close}>
          <LineIcon name="close" />
        </Button>
      </div>
      <div className="mb-2 flex items-center gap-2.5">
        <EntryIcon kind={entry.kind} className="size-7" />
        <span className="min-w-0 text-[15px] font-semibold break-words">{stem}</span>
      </div>
      <dl>
        <Row label="Source">
          <PlaceLabel sourceId={entry.sourceId} path="" />
        </Row>
        <Row label="Location">{entry.path}</Row>
        <Row label="Access">
          <AccessPill canWrite={entry.canWrite} />
        </Row>
        <Row label="Modified">{formatWhen(entry.modifiedAt)}</Row>
        <Row label="Size">{formatSize(entry.size)}</Row>
        <Row label="Format">
          {entry.kind && `${KIND_NAMES[entry.kind].one} (.${extension.toLowerCase()})`}
        </Row>
      </dl>
      <div className="mt-4 flex gap-2 *:flex-1">
        <Button onClick={() => openFile(entry)}>Open</Button>
        {findSource(entry.sourceId) && (
          <Button
            variant="secondary"
            onClick={() => {
              close();
              navigate(folderPath(folder));
            }}
          >
            Show in Folder
          </Button>
        )}
      </div>
    </aside>
  );
};
