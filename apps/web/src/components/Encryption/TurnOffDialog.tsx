import Button from "@web/components/Button/Button";
import { Modal } from "@web/components/Modal/Modal";
import { Notice } from "@web/components/Notice/Notice";
import { turnOffEncryption } from "@web/encryption/switch";
import { useAction } from "@web/hooks/useAction";
import { useLibrary } from "@web/library/context";
import { type FC, useState } from "react";

export const TurnOffDialog: FC<{ onClose: () => void }> = ({ onClose }) => {
  const { refresh } = useLibrary();
  const [left, setLeft] = useState<number>();
  const { isRunning, error, run } = useAction();

  const submit = async () => {
    const isOff = await run(() => turnOffEncryption(setLeft));
    refresh();
    if (isOff) {
      onClose();
    }
  };

  return (
    <Modal
      title="Turn Off Encryption"
      onClose={onClose}
      onSubmit={submit}
      footer={
        <>
          <Button variant="secondary" data-focus onClick={onClose}>
            Cancel
          </Button>
          <Button type="submit" variant="danger" disabled={isRunning}>
            {isRunning ? "One Moment" : "Turn Off"}
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-3">
        <p>
          Your files are stored so that the server can read them again. The recovery key and the
          security keys stop working.
        </p>
        {isRunning && left !== undefined && (
          <p role="status">{left} left. Keep this window open.</p>
        )}
        {error && <Notice tone="error">{error}</Notice>}
      </div>
    </Modal>
  );
};
