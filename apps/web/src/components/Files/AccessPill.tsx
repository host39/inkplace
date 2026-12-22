import { LineIcon } from "@web/components/Icon/LineIcon";
import type { FC } from "react";

export const AccessPill: FC<{ canWrite: boolean }> = ({ canWrite }) =>
  canWrite ? (
    <span className="pill bg-success-soft text-success">Can Edit</span>
  ) : (
    <span className="pill bg-hover text-muted">
      <LineIcon name="eye" className="size-3.5" />
      View Only
    </span>
  );
