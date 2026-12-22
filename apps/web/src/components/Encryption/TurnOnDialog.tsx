import { type SignedIn, signIn } from "@web/api/routes/accounts";
import Button from "@web/components/Button/Button";
import { RecoveryKey } from "@web/components/Encryption/RecoveryKey";
import { Field } from "@web/components/Form/Field";
import { Modal } from "@web/components/Modal/Modal";
import { Notice } from "@web/components/Notice/Notice";
import { loadModule } from "@web/encryption/module";
import { encryptPlainFiles } from "@web/encryption/switch";
import { endSession, startVault } from "@web/encryption/vault";
import { useAction } from "@web/hooks/useAction";
import { useLibrary } from "@web/library/context";
import { useSession } from "@web/session/context";
import { type FC, useEffect, useRef, useState } from "react";

type Step = "password" | "recovery" | "files";

const BUTTONS: Record<Step, string> = {
  password: "Continue",
  recovery: "Turn On",
  files: "Try Again",
};

/** Proves the password, hands out the recovery key, and only then makes the key and encrypts. */
export const TurnOnDialog: FC<{ onClose: () => void }> = ({ onClose }) => {
  const { user } = useSession();
  const { refresh } = useLibrary();
  const [step, setStep] = useState<Step>("password");
  const [password, setPassword] = useState("");
  const [recoveryKey, setRecoveryKey] = useState("");
  const [isSaved, setIsSaved] = useState(false);
  const [left, setLeft] = useState(0);
  const session = useRef<SignedIn>(undefined);
  const { isRunning, error, run } = useAction();

  useEffect(
    () => () => {
      if (session.current) {
        endSession(session.current.token);
      }
    },
    []
  );

  const encrypt = async () => {
    await encryptPlainFiles(setLeft);
    refresh();
    onClose();
  };

  const steps: Record<Step, () => Promise<void>> = {
    password: async () => {
      session.current = await signIn(user.username, password);
      const { newRecoveryKey } = await loadModule();
      setRecoveryKey(newRecoveryKey());
      setStep("recovery");
    },
    recovery: async () => {
      if (session.current) {
        await startVault(session.current, recoveryKey);
        setStep("files");
        await encrypt();
      }
    },
    files: encrypt,
  };

  return (
    <Modal
      title={step === "recovery" ? "Save Your Recovery Key" : "Turn On Encryption"}
      onClose={onClose}
      onSubmit={() => run(steps[step])}
      footer={
        <>
          <Button variant="secondary" onClick={onClose}>
            {step === "files" ? "Close" : "Cancel"}
          </Button>
          <Button type="submit" disabled={isRunning || (step === "recovery" && !isSaved)}>
            {isRunning ? "One Moment" : BUTTONS[step]}
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-4">
        {step === "password" && (
          <>
            <p>Enter your password. It is going to unlock your files.</p>
            <Field
              label="Password"
              type="password"
              autoComplete="current-password"
              required
              data-focus
              value={password}
              onChange={(event) => setPassword(event.target.value)}
            />
          </>
        )}
        {step === "recovery" && (
          <RecoveryKey value={recoveryKey} isSaved={isSaved} onSaved={setIsSaved} />
        )}
        {step === "files" && (
          <p role="status">
            {isRunning ? `Encrypting your files, ${left} left.` : "Encryption is on."} You can close
            this window. Inkspace goes on whenever it is open and unlocked.
          </p>
        )}
        {error && <Notice tone="error">{error}</Notice>}
      </div>
    </Modal>
  );
};
