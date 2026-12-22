import type { PlaceDto } from "@inkspace/contracts";
import { PlaceLabel } from "@web/components/Files/PlaceLabel";
import { joinPath } from "@web/library/files";
import type { FC } from "react";

/** Says in full where a file is going to be. */
export const SavesTo: FC<{ folder: PlaceDto; name: string }> = ({ folder, name }) => (
  <div className="flex items-center gap-2 text-[13px] text-muted">
    <span className="shrink-0">Saves to</span>
    <span className="min-w-0 font-medium text-ink">
      <PlaceLabel sourceId={folder.sourceId} path={joinPath(folder.path, name)} />
    </span>
  </div>
);
