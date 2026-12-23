import type { FC, ReactNode } from "react";

/** A key of the keyboard. */
export const Key: FC<{ children: ReactNode; className?: string }> = ({
  children,
  className = "",
}) => (
  <kbd
    className={`min-w-5 rounded border border-line bg-surface px-1.5 text-center font-sans text-[11px] leading-[18px] font-medium shadow-[0_1px_0_var(--line)] ${className}`}
  >
    {children}
  </kbd>
);
