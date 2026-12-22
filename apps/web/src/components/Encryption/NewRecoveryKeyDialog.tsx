import Button from "@web/components/Button/Button";
import { RecoveryKey } from "@web/components/Encryption/RecoveryKey";
import { Modal } from "@web/components/Modal/Modal";
import { Notice } from "@web/components/Notice/Notice";
import { loadModule } from "@web/encryption/module";
import { updateVault } from "@web/encryption/vault";
import { useAction } from "@web/hooks/useAction";
import { useRemote } from "@web/hooks/useRemote";
import { type FC, useState } from "react";

/** The old key works until the new one is saved. */
export const NewRecoveryKeyDialog: FC<{ onClose: () => void }> = ({ onClose }) => {
  const { data: value } = useRemote("recovery-key", async () =>
    (await loadModule()).newRecoveryKey()
  );
  const [isSaved, setIsSaved] = useState(false);
  const { isRunning, error, run } = useAction();

  const submit = async (next: string) => {
    if (await run(() => updateVault((key, header) => key.setRecoveryKey(header, next)))) {
      onClose();
    }
  };

  return (
    value && (
      <Modal
        title="New Recovery Key"
        onClose={onClose}
        onSubmit={() => submit(value)}
        footer={
          <>
            <Button variant="secondary" onClick={onClose}>
              Cancel
            </Button>
            <Button type="submit" disabled={isRunning || !isSaved}>
              Replace the Old Key
            </Button>
          </>
        }
      >
        <div className="flex flex-col gap-4">
          <RecoveryKey value={value} isSaved={isSaved} onSaved={setIsSaved} />
          {error && <Notice tone="error">{error}</Notice>}
        </div>
      </Modal>
    )
  );
};
