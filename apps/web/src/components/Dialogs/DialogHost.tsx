import { disconnectAccount } from "@web/api/routes/connections";
import { ConfirmDialog } from "@web/components/Dialogs/ConfirmDialog";
import { ConnectDialog } from "@web/components/Dialogs/ConnectDialog";
import { CreateDialog } from "@web/components/Dialogs/CreateDialog";
import { SaveCopyDialog } from "@web/components/Dialogs/SaveCopyDialog";
import { ShortcutsDialog } from "@web/components/Dialogs/ShortcutsDialog";
import { UploadDialog } from "@web/components/Dialogs/UploadDialog";
import { UnlockDialog } from "@web/components/Encryption/UnlockDialog";
import { useLibrary } from "@web/library/context";
import { deleteDocument } from "@web/library/documents";
import type { FC } from "react";

export const DialogHost: FC = () => {
  const { dialog, openDialog, refresh, showDetails } = useLibrary();
  const close = () => openDialog(undefined);

  switch (dialog?.type) {
    case "create":
      return <CreateDialog initialKind={dialog.kind} />;
    case "upload":
      return <UploadDialog />;
    case "copy":
      return <SaveCopyDialog place={dialog.place} isElsewhere={dialog.isElsewhere} />;
    case "connect":
      return <ConnectDialog />;
    case "unlock":
      return <UnlockDialog onClose={close} />;
    case "shortcuts":
      return <ShortcutsDialog />;
    case "delete":
      return (
        <ConfirmDialog
          title="Delete File"
          confirmLabel="Delete"
          onClose={close}
          onConfirm={async () => {
            await deleteDocument(dialog.entry);
            showDetails(undefined);
            refresh();
          }}
        >
          <strong className="font-medium">{dialog.entry.name}</strong> will be gone for good.
        </ConfirmDialog>
      );
    case "disconnect":
      return (
        <ConfirmDialog
          title={`Disconnect ${dialog.source.name}`}
          confirmLabel="Disconnect"
          onClose={close}
          onConfirm={async () => {
            await disconnectAccount(dialog.source.id);
            refresh();
          }}
        >
          Its files stay where they are and no longer show up here.
        </ConfirmDialog>
      );
    default:
      return null;
  }
};
