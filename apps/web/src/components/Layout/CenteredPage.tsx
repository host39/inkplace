import type { FC, ReactNode } from "react";

type CenteredPageProps = {
  children: ReactNode;
};

export const CenteredPage: FC<CenteredPageProps> = ({ children }) => (
  <div className="flex min-h-full flex-1 items-center justify-center px-4 py-8">
    <div className="w-full max-w-md text-center">{children}</div>
  </div>
);
