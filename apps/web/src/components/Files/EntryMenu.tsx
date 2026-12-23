import type { EntryDto } from "@inkspace/contracts";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { Menu } from "@web/components/Menu/Menu";
import { MenuItem } from "@web/components/Menu/MenuItem";
import type { Action } from "@web/hooks/useAction";
import { useLibrary } from "@web/library/context";
import { downloadFile } from "@web/library/download";
import { canDeleteFrom, parentPath } from "@web/library/files";
import { folderPath } from "@web/routes/path";
import type { FC } from "react";
import { useNavigate } from "react-router-dom";

type EntryMenuProps = {
  entry: EntryDto;
  /** Runs downloads, so the list can say when one fails. */
  action: Action;
  /** Absent where the list already shows the folder. */
  showsFolder?: boolean;
};

export const EntryMenu: FC<EntryMenuProps> = ({ entry, action, showsFolder = false }) => {
  const { findSource, openDialog, showDetails } = useLibrary();
  const navigate = useNavigate();
  const folder = { sourceId: entry.sourceId, path: parentPath(entry.path) };

  return (
    <Menu
      label={`Actions for ${entry.name}`}
      trigger={<LineIcon name="more" />}
      triggerClassName="inline-flex size-9 items-center justify-center rounded-md hover:bg-hover sm:size-8"
    >
      <MenuItem icon="info" onSelect={() => showDetails(entry)}>
        Details
      </MenuItem>
      {entry.isReachable && (
        <>
          {showsFolder && (
            <MenuItem icon="folder" onSelect={() => navigate(folderPath(folder))}>
              Show in Folder
            </MenuItem>
          )}
          <MenuItem icon="download" onSelect={() => action.run(() => downloadFile(entry))}>
            Download
          </MenuItem>
          <MenuItem
            icon="copy"
            onSelect={() =>
              openDialog({ type: "copy", place: entry, isElsewhere: !entry.canWrite })
            }
          >
            Save a Copy
          </MenuItem>
          {canDeleteFrom(findSource(entry.sourceId)) && (
            <MenuItem icon="trash" isDanger onSelect={() => openDialog({ type: "delete", entry })}>
              Delete
            </MenuItem>
          )}
        </>
      )}
    </Menu>
  );
};
