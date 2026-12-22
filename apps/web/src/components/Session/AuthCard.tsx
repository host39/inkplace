import icon from "@web/assets/images/inkspace-icon.svg";
import type { FC, ReactNode } from "react";

type AuthCardProps = {
  title: string;
  children: ReactNode;
};

export const AuthCard: FC<AuthCardProps> = ({ title, children }) => (
  <main className="flex min-h-dvh items-center justify-center p-4">
    <div className="flex w-full max-w-[400px] flex-col gap-4 rounded-xl border border-line bg-surface p-7">
      <div className="flex items-center gap-2.5 text-xl font-semibold">
        <img src={icon} alt="" className="size-8" />
        Inkspace
      </div>
      <h1 className="text-lg font-semibold">{title}</h1>
      {children}
    </div>
  </main>
);
