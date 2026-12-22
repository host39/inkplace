import type { SourceStatusDto } from "@inkspace/contracts";
import Button from "@web/components/Button/Button";
import { Notice } from "@web/components/Notice/Notice";
import { useLibrary } from "@web/library/context";
import type { FC } from "react";

type SourceTroublesProps = {
  statuses: SourceStatusDto[];
  onRetry: () => void;
};

/** Names the sources that are missing from a list. The rest of the list works without them. */
export const SourceTroubles: FC<SourceTroublesProps> = ({ statuses, onRetry }) => {
  const { openDialog } = useLibrary();
  return statuses
    .filter((status) => status.error)
    .map(({ source, code, error }) => (
      <Notice
        key={source.id}
        tone="warning"
        actions={
          <>
            {code === "SOURCE_SIGN_IN_EXPIRED" && (
              <Button variant="secondary" onClick={() => openDialog({ type: "connect" })}>
                Sign In Again
              </Button>
            )}
            {code === "LOCKED" ? (
              <Button variant="secondary" onClick={() => openDialog({ type: "unlock" })}>
                Unlock
              </Button>
            ) : (
              <Button variant="secondary" onClick={onRetry}>
                Try Again
              </Button>
            )}
          </>
        }
      >
        {error}
      </Notice>
    ));
};
