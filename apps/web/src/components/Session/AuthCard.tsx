import icon from "@web/assets/images/inkspace-icon.svg";
import type { FC, ReactNode } from "react";

type AuthCardProps = {
  title: string;
  children: ReactNode;
};

export const AuthCard: FC<AuthCardProps> = ({ title, children }) => (
  <main className="flex min-h-dvh items-center justify-center p-4 max-sm:items-start max-sm:bg-surface max-sm:p-6 max-sm:pt-14">
    <div className="flex w-full max-w-[440px] flex-col gap-4 rounded-xl border border-line bg-surface p-8 max-sm:border-0 max-sm:p-0">
      <div className="flex items-center gap-2.5 text-xl font-semibold">
        <img src={icon} alt="" className="size-9" />
        Inkspace
      </div>
      <h1 className="text-lg font-semibold">{title}</h1>
      {children}
    </div>
  </main>
);
