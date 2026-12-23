import type { PlaceDto } from "@inkspace/contracts";
import { PlaceLabel } from "@web/components/Files/PlaceLabel";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { joinPath } from "@web/library/files";
import type { FC } from "react";

/** Says in full where a file is going to be. */
export const SavesTo: FC<{ folder: PlaceDto; name: string; label?: string }> = ({
  folder,
  name,
  label = "Saves to",
}) => (
  <div className="flex items-center gap-2 text-[13px] text-muted">
    <LineIcon name="folder" className="size-4" />
    <span className="shrink-0">{label}</span>
    <span className="min-w-0 font-semibold text-ink">
      <PlaceLabel sourceId={folder.sourceId} path={joinPath(folder.path, name)} />
    </span>
  </div>
);
