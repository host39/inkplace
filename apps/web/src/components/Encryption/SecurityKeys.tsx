import type { VaultSlotResponse } from "@rsauth/contracts";
import Button from "@web/components/Button/Button";
import { ConfirmDialog } from "@web/components/Dialogs/ConfirmDialog";
import { Field } from "@web/components/Form/Field";
import { Modal } from "@web/components/Modal/Modal";
import { Notice } from "@web/components/Notice/Notice";
import { addSecurityKey } from "@web/encryption/securityKeys";
import { updateVault } from "@web/encryption/vault";
import { useAction } from "@web/hooks/useAction";
import { useSession } from "@web/session/context";
import { type FC, useState } from "react";

const AddDialog: FC<{ onClose: () => void }> = ({ onClose }) => {
  const { user } = useSession();
  const [name, setName] = useState("Security Key");
  const { isRunning, error, run } = useAction();
  const submit = async () => {
    if (await run(() => addSecurityKey(user, name.trim()))) {
      onClose();
    }
  };
  return (
    <Modal
      title="Add a Security Key"
      onClose={onClose}
      onSubmit={submit}
      footer={
        <>
          <Button variant="secondary" onClick={onClose}>
            Cancel
          </Button>
          <Button type="submit" disabled={isRunning}>
            {isRunning ? "Waiting for the Key" : "Add"}
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-4">
        <Field
          label="Name"
          data-focus
          required
          maxLength={64}
          value={name}
          onChange={(event) => setName(event.target.value)}
        />
        <p className="text-muted">The browser asks for the key twice.</p>
        {error && <Notice tone="error">{error}</Notice>}
      </div>
    </Modal>
  );
};

/** Security keys and passkeys that unlock Inkspace Storage on this site. */
export const SecurityKeys: FC<{ slots: VaultSlotResponse[] }> = ({ slots }) => {
  const [isAdding, setIsAdding] = useState(false);
  const [removed, setRemoved] = useState<VaultSlotResponse>();
  return (
    <>
      <div className="flex flex-col items-end gap-2">
        {slots.map((slot) => (
          <div key={slot.id} className="flex items-center gap-3">
            <span>{slot.label || "Security Key"}</span>
            <Button variant="secondary" onClick={() => setRemoved(slot)}>
              Remove
            </Button>
          </div>
        ))}
        <Button variant="secondary" onClick={() => setIsAdding(true)}>
          Add
        </Button>
      </div>
      {isAdding && <AddDialog onClose={() => setIsAdding(false)} />}
      {removed && (
        <ConfirmDialog
          title="Remove Security Key"
          confirmLabel="Remove"
          onClose={() => setRemoved(undefined)}
          onConfirm={() => updateVault((key, header) => key.removeSecurityKey(header, removed.id))}
        >
          <strong className="font-medium">{removed.label}</strong> no longer unlocks your files.
        </ConfirmDialog>
      )}
    </>
  );
};
