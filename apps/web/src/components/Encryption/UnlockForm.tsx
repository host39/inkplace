import Button from "@web/components/Button/Button";
import { Field } from "@web/components/Form/Field";
import { Notice } from "@web/components/Notice/Notice";
import { hasSecurityKeys, unlockWithSecurityKey } from "@web/encryption/securityKeys";
import { getVault, settleDoubt, unlock, unlockWithPassword, useVault } from "@web/encryption/vault";
import { useAction } from "@web/hooks/useAction";
import { useSession } from "@web/session/context";
import { type FC, useState } from "react";

/** The server took something back that this browser knew better. */
const Doubt: FC<{ onOff?: () => void }> = ({ onOff }) => {
  const { doubt, header } = useVault();
  const { isRunning, error, run } = useAction();
  const settle = async () => {
    if ((await run(settleDoubt)) && getVault().lock === "off") {
      onOff?.();
    }
  };
  return (
    <div className="flex flex-col gap-3">
      <Notice tone="error">{doubt}</Notice>
      <p>
        Continue only if you turned encryption off on another device, or if the administrator
        restored a backup. Otherwise somebody may be trying to read your files.
      </p>
      {!header && <p>If you continue, the server can read what you store in Inkspace Storage.</p>}
      {error && <Notice tone="error">{error}</Notice>}
      <Button variant="danger" className="self-start" disabled={isRunning} onClick={settle}>
        I Know Why, Continue
      </Button>
    </div>
  );
};

/** Every way to unlock Inkspace Storage that the account has. */
export const UnlockForm: FC<{ onUnlocked?: () => void }> = ({ onUnlocked }) => {
  const { lock, header } = useVault();
  const { user } = useSession();
  const [usesRecoveryKey, setUsesRecoveryKey] = useState(false);
  const [secret, setSecret] = useState("");
  const { isRunning, error, run } = useAction();
  const hasKey = header?.slots.some((slot) => slot.kind === "security_key") && hasSecurityKeys();

  const open = async (task: () => Promise<void>) => {
    if (await run(task)) {
      onUnlocked?.();
    }
  };

  if (lock === "doubtful") {
    return <Doubt onOff={onUnlocked} />;
  }
  return (
    <form
      className="flex flex-col gap-4"
      onSubmit={(event) => {
        event.preventDefault();
        open(() =>
          usesRecoveryKey
            ? unlock("recovery_key", secret)
            : unlockWithPassword(user.username, secret)
        );
      }}
    >
      {usesRecoveryKey ? (
        <Field
          key="recovery"
          label="Recovery Key"
          autoComplete="off"
          autoCapitalize="characters"
          spellCheck={false}
          required
          autoFocus
          value={secret}
          onChange={(event) => setSecret(event.target.value)}
        />
      ) : (
        <Field
          key="password"
          label="Password"
          type="password"
          autoComplete="current-password"
          required
          data-focus
          value={secret}
          onChange={(event) => setSecret(event.target.value)}
        />
      )}
      {error && <Notice tone="error">{error}</Notice>}
      <div className="flex flex-wrap gap-2">
        <Button type="submit" disabled={isRunning}>
          {isRunning ? "Unlocking" : "Unlock"}
        </Button>
        {hasKey && (
          <Button
            variant="secondary"
            disabled={isRunning}
            onClick={() => open(unlockWithSecurityKey)}
          >
            Use a Security Key
          </Button>
        )}
        <Button
          variant="secondary"
          onClick={() => {
            setSecret("");
            setUsesRecoveryKey((uses) => !uses);
          }}
        >
          {usesRecoveryKey ? "Use the Password" : "Use the Recovery Key"}
        </Button>
      </div>
    </form>
  );
};
