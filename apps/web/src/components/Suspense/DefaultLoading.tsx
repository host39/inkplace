import type { FC } from "react";

type DefaultLoadingProps = {
  /** What is loading, when that takes longer than a moment. */
  label?: string;
};

export const DefaultLoading: FC<DefaultLoadingProps> = ({ label = "Loading" }) => (
  <div role="status" className="flex min-h-40 flex-1 items-center justify-center gap-3 text-muted">
    <span
      aria-hidden="true"
      className="size-5 animate-spin rounded-full border-2 border-line border-t-accent motion-reduce:animate-none"
    />
    {label}
  </div>
);
