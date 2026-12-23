import Button from "@web/components/Button/Button";
import { useLibrary } from "@web/library/context";
import type { FC, ReactNode } from "react";

type TroubleActionsProps = {
  code?: string;
  /** What to do when waiting may be enough. */
  children: ReactNode;
};

/** The button that gets a source going again. */
export const TroubleActions: FC<TroubleActionsProps> = ({ code, children }) => {
  const { openDialog } = useLibrary();
  if (code === "LOCKED") {
    return (
      <Button variant="secondary" onClick={() => openDialog({ type: "unlock" })}>
        Unlock
      </Button>
    );
  }
  return (
    <>
      {code === "SOURCE_SIGN_IN_EXPIRED" && (
        <Button variant="secondary" onClick={() => openDialog({ type: "connect" })}>
          Sign In Again
        </Button>
      )}
      {children}
    </>
  );
};
