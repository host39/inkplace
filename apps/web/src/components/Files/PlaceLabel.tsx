import { SourceBadge } from "@web/components/Icon/SourceBadge";
import { useLibrary } from "@web/library/context";
import { describePlace, SERVER_PATHS } from "@web/library/files";
import type { FC } from "react";

type PlaceLabelProps = {
  sourceId: string;
  /** A folder, or a file when the name should show too. Without it only the source shows. */
  path?: string;
};

/** `Nextcloud › Projects › Homelab` with the badge of the source. */
export const PlaceLabel: FC<PlaceLabelProps> = ({ sourceId, path }) => {
  const source = useLibrary().findSource(sourceId);
  const isFolder = source?.kind === "folder";
  const label = path === undefined && isFolder ? SERVER_PATHS : describePlace(source, path ?? "");
  return (
    <span className="flex min-w-0 items-center gap-1.5">
      {source && <SourceBadge kind={source.kind} />}
      <span className="truncate" title={label}>
        {label}
      </span>
    </span>
  );
};
