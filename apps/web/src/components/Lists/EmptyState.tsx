import type { FC, ReactNode } from "react";

type EmptyStateProps = {
  title: string;
  /** What to do about it. */
  children?: ReactNode;
};

export const EmptyState: FC<EmptyStateProps> = ({ title, children }) => (
  <div className="flex flex-col items-center gap-3 py-14 text-center">
    <p className="font-medium text-muted">{title}</p>
    {children && <div className="flex gap-2">{children}</div>}
  </div>
);
