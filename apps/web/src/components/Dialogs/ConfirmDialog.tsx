import Button from "@web/components/Button/Button";
import { Modal } from "@web/components/Modal/Modal";
import { Notice } from "@web/components/Notice/Notice";
import { useAction } from "@web/hooks/useAction";
import type { FC, ReactNode } from "react";

type ConfirmDialogProps = {
  title: string;
  confirmLabel: string;
  children: ReactNode;
  onConfirm: () => Promise<unknown>;
  onClose: () => void;
};

/** Asks before something that cannot be taken back. */
export const ConfirmDialog: FC<ConfirmDialogProps> = ({
  title,
  confirmLabel,
  children,
  onConfirm,
  onClose,
}) => {
  const { isRunning, error, run } = useAction();
  return (
    <Modal
      title={title}
      onClose={onClose}
      onSubmit={async () => {
        if (await run(onConfirm)) {
          onClose();
        }
      }}
      footer={
        <>
          <Button variant="secondary" data-focus onClick={onClose}>
            Cancel
          </Button>
          <Button type="submit" variant="danger" disabled={isRunning}>
            {confirmLabel}
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-3 break-words">
        <p>{children}</p>
        {error && <Notice tone="error">{error}</Notice>}
      </div>
    </Modal>
  );
};
