import type { SourceDto } from "@inkspace/contracts";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { useLibrary } from "@web/library/context";
import type { FC } from "react";

/** Whether a source gives its files right now. */
export const StatePill: FC<{ source: SourceDto; hasIcon?: boolean }> = ({ source, hasIcon }) => {
  const { troubles, checks } = useLibrary();
  const trouble = troubles.get(source.id);
  if (trouble?.code === "LOCKED") {
    return <span className="pill bg-warning-soft text-warning">Locked</span>;
  }
  if (trouble?.code === "SOURCE_SIGN_IN_EXPIRED") {
    return <span className="pill bg-warning-soft text-warning">Signed Out</span>;
  }
  if (trouble && source.kind === "folder") {
    return <span className="pill bg-hover text-muted">Not Mounted</span>;
  }
  if (trouble) {
    return <span className="pill bg-danger-soft text-danger">Unreachable</span>;
  }
  if (!checks.has(source.id)) {
    return <span className="pill bg-hover text-muted">Checking</span>;
  }
  return (
    <span className="pill bg-success-soft text-success">
      {hasIcon && <LineIcon name="check" className="size-3.5" />}
      Connected
    </span>
  );
};
