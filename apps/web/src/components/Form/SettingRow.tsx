import type { FC, ReactNode } from "react";

type SettingRowProps = {
  label: string;
  children: ReactNode;
};

export const SettingRow: FC<SettingRowProps> = ({ label, children }) => (
  <div className="flex min-h-16 flex-wrap items-center justify-between gap-3 border-b border-line py-3">
    <h2 className="font-medium">{label}</h2>
    {children}
  </div>
);
