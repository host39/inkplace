import { SourceBadge } from "@web/components/Icon/SourceBadge";
import { useLibrary } from "@web/library/context";
import { describePlace } from "@web/library/files";
import type { FC } from "react";

type PlaceLabelProps = {
  sourceId: string;
  /** A folder, or a file when the name should show too. */
  path: string;
};

/** `Nextcloud › Projects › Homelab` with the badge of the source. */
export const PlaceLabel: FC<PlaceLabelProps> = ({ sourceId, path }) => {
  const source = useLibrary().findSource(sourceId);
  const label = describePlace(source?.name ?? "Disconnected Source", path);
  return (
    <span className="flex min-w-0 items-center gap-1.5">
      {source && <SourceBadge source={source} />}
      <span className="truncate" title={label}>
        {label}
      </span>
    </span>
  );
};
