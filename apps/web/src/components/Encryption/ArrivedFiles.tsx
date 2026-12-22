import Button from "@web/components/Button/Button";
import { Notice } from "@web/components/Notice/Notice";
import { dismissArrived, useVault } from "@web/encryption/vault";
import type { FC } from "react";

/** Files that the server had unencrypted after everything was encrypted. Anybody can have made them. */
export const ArrivedFiles: FC = () => {
  const { arrived } = useVault();
  return (
    arrived.length > 0 && (
      <Notice
        tone="warning"
        actions={
          <Button variant="secondary" onClick={dismissArrived}>
            Got It
          </Button>
        }
      >
        <strong className="font-semibold">Files From the Server. </strong>
        These came unencrypted and are encrypted now: {arrived.join(", ")}. Inkspace makes such
        copies when it cannot save a document of another source. If you do not expect them, do not
        trust what they say.
      </Notice>
    )
  );
};
