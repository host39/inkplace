import type { FC } from "react";

/** The bar at the top of a sheet on a phone. */
export const SheetHandle: FC<{ className?: string }> = ({ className = "" }) => (
  <span
    aria-hidden="true"
    className={`mx-auto -mt-2 mb-3 block h-1 w-10 shrink-0 rounded-full bg-line ${className}`}
  />
);
