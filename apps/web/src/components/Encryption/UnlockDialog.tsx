import { UnlockForm } from "@web/components/Encryption/UnlockForm";
import { Modal } from "@web/components/Modal/Modal";
import type { FC } from "react";

export const UnlockDialog: FC<{ onClose: () => void }> = ({ onClose }) => (
  <Modal title="Unlock My Files" onClose={onClose}>
    <UnlockForm onUnlocked={onClose} />
  </Modal>
);
