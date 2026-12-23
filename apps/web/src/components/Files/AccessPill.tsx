import type { EntryDto } from "@inkspace/contracts";
import { LineIcon } from "@web/components/Icon/LineIcon";
import type { FC } from "react";

type AccessPillProps = {
  entry: Pick<EntryDto, "canWrite" | "isReachable">;
};

/** What the person can do with a file right now. */
export const AccessPill: FC<AccessPillProps> = ({ entry: { canWrite, isReachable } }) => {
  if (!isReachable) {
    return (
      <span className="pill bg-danger-soft text-danger">
        <LineIcon name="alert" className="size-3.5" />
        Source Unreachable
      </span>
    );
  }
  return canWrite ? (
    <span className="pill bg-success-soft text-success">Can Edit</span>
  ) : (
    <span className="pill bg-hover text-muted">
      <LineIcon name="eye" className="size-3.5" />
      View Only
    </span>
  );
};
