import type { FC, ReactNode } from "react";

type SettingRowProps = {
  label: string;
  /** What the choice does. */
  hint?: string;
  children: ReactNode;
};

export const SettingRow: FC<SettingRowProps> = ({ label, hint, children }) => (
  <div className="flex min-h-[60px] flex-wrap items-center justify-between gap-x-6 gap-y-2.5 border-b border-line py-3.5">
    <div className="min-w-0">
      <h3 className="font-medium md:font-semibold">{label}</h3>
      {hint && <p className="mt-0.5 text-[13px] text-muted max-md:hidden">{hint}</p>}
    </div>
    {children}
  </div>
);
