import { Notice } from "@web/components/Notice/Notice";
import { useVault } from "@web/encryption/vault";
import type { FC } from "react";

/** Files that are still plain because somebody has them open in the editor of the server. */
export const WaitingFiles: FC = () => {
  const { waiting } = useVault();
  return (
    waiting.length > 0 && (
      <Notice tone="warning">
        <strong className="font-semibold">Not Encrypted Yet. </strong>
        Close these files in the editor, and they follow within a few minutes: {waiting.join(", ")}
      </Notice>
    )
  );
};
