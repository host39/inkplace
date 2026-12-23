import type { VaultResponse } from "@rsauth/contracts";
import Button from "@web/components/Button/Button";
import { ArrivedFiles } from "@web/components/Encryption/ArrivedFiles";
import { NewRecoveryKeyDialog } from "@web/components/Encryption/NewRecoveryKeyDialog";
import { SecurityKeys } from "@web/components/Encryption/SecurityKeys";
import { TurnOffDialog } from "@web/components/Encryption/TurnOffDialog";
import { TurnOnDialog } from "@web/components/Encryption/TurnOnDialog";
import { UnlockForm } from "@web/components/Encryption/UnlockForm";
import { WaitingFiles } from "@web/components/Encryption/WaitingFiles";
import { SettingRow } from "@web/components/Form/SettingRow";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Notice } from "@web/components/Notice/Notice";
import { hasSecurityKeys } from "@web/encryption/securityKeys";
import { useVault } from "@web/encryption/vault";
import { type FC, useState } from "react";

const Off: FC<{ onTurnOn: () => void }> = ({ onTurnOn }) => {
  const { isAvailable, editorUrl } = useVault();
  if (!isAvailable) {
    return <Notice tone="info">This server does not offer encryption.</Notice>;
  }
  if (!isSecureContext) {
    return <Notice tone="warning">Encryption needs an address that starts with https.</Notice>;
  }
  return (
    <>
      <ul className="flex list-disc flex-col gap-1.5 pl-5">
        <li>Names and contents of Inkspace Storage can only be read on your devices.</li>
        <li>Files in other sources stay as they are.</li>
        <li>
          {editorUrl
            ? "Documents open in an editor that runs in your browser, without editing together."
            : "This server has no editor for encrypted documents. You can only download them."}
        </li>
        <li>Without your password and your recovery key, nobody can get your files back.</li>
      </ul>
      <Button className="self-start" onClick={onTurnOn}>
        Turn On
      </Button>
    </>
  );
};

const On: FC<{ header: VaultResponse; onTurnOff: () => void }> = ({ header, onTurnOff }) => {
  const [isReplacing, setIsReplacing] = useState(false);
  return (
    <div>
      <WaitingFiles />
      <ArrivedFiles />
      <SettingRow label="Names and Contents of Inkspace Storage">
        <span className="pill bg-success-soft text-success">Encrypted</span>
      </SettingRow>
      <SettingRow label="Recovery Key">
        <Button variant="secondary" onClick={() => setIsReplacing(true)}>
          Replace
        </Button>
      </SettingRow>
      {hasSecurityKeys() && (
        <SettingRow label="Security Keys">
          <SecurityKeys slots={header.slots.filter((slot) => slot.kind === "security_key")} />
        </SettingRow>
      )}
      <SettingRow label="Encryption">
        <Button variant="secondary" onClick={onTurnOff}>
          Turn Off
        </Button>
      </SettingRow>
      {isReplacing && <NewRecoveryKeyDialog onClose={() => setIsReplacing(false)} />}
    </div>
  );
};

/** End-to-end encryption of Inkspace Storage. */
const EncryptionPage: FC = () => {
  const { lock, header } = useVault();
  const [dialog, setDialog] = useState<"on" | "off">();
  const close = () => setDialog(undefined);
  return (
    <div className="flex max-w-3xl flex-col gap-4">
      <PageTitle page="Encryption" />
      <h1 className="page-heading">Encryption</h1>
      {lock === "off" && <Off onTurnOn={() => setDialog("on")} />}
      {lock === "open" && header && <On header={header} onTurnOff={() => setDialog("off")} />}
      {(lock === "locked" || lock === "doubtful") && (
        <div className="max-w-md">
          <UnlockForm />
        </div>
      )}
      {/* These stay open while the encryption changes behind them. */}
      {dialog === "on" && <TurnOnDialog onClose={close} />}
      {dialog === "off" && <TurnOffDialog onClose={close} />}
    </div>
  );
};

export default EncryptionPage;
