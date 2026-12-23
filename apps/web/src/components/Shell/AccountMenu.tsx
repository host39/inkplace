import { LineIcon } from "@web/components/Icon/LineIcon";
import { Menu } from "@web/components/Menu/Menu";
import { MenuItem } from "@web/components/Menu/MenuItem";
import { changeServer, isApp } from "@web/device/app";
import { useLibrary } from "@web/library/context";
import path from "@web/routes/path";
import { useSession } from "@web/session/context";
import type { FC } from "react";
import { useNavigate } from "react-router-dom";

function initials(name: string): string {
  const words = name.trim().split(/\s+/);
  const letters = words.length > 1 ? [words[0], words[words.length - 1]] : [words[0]];
  return letters
    .map((word) => Array.from(word ?? "")[0] ?? "")
    .join("")
    .toUpperCase();
}

export const Avatar: FC<{ name: string }> = ({ name }) => (
  <span
    aria-hidden="true"
    className="flex size-[30px] shrink-0 items-center justify-center rounded-full bg-[#7a4a21] text-xs font-semibold text-white"
  >
    {initials(name)}
  </span>
);

type AccountMenuProps = {
  /** Leaves out the name, where a document needs the room. */
  isCompact?: boolean;
};

export const AccountMenu: FC<AccountMenuProps> = ({ isCompact = false }) => {
  const { user, signOut } = useSession();
  const { openDialog } = useLibrary();
  const navigate = useNavigate();

  return (
    <Menu
      label="Account"
      trigger={
        <>
          <Avatar name={user.displayName} />
          {!isCompact && (
            <span className="max-w-40 truncate text-[13px] font-medium max-md:hidden">
              {user.displayName}
            </span>
          )}
          <LineIcon name="more" className="ml-1 size-[18px]" />
        </>
      }
      triggerClassName="flex items-center gap-2 rounded-md p-1 hover:bg-hover"
    >
      <div className="mb-1 min-w-56 border-b border-line px-2.5 pt-1 pb-2.5">
        <div className="font-medium">{user.displayName}</div>
        <div className="text-xs text-muted">
          {user.username} · {window.location.host}
        </div>
      </div>
      <MenuItem icon="settings" onSelect={() => navigate(path.settings)}>
        Settings
      </MenuItem>
      <MenuItem icon="help" shortcut="Shift ?" onSelect={() => openDialog({ type: "shortcuts" })}>
        Help
      </MenuItem>
      {isApp && (
        <MenuItem icon="server" onSelect={changeServer}>
          Change Server
        </MenuItem>
      )}
      <MenuItem icon="signOut" onSelect={signOut}>
        Sign Out
      </MenuItem>
    </Menu>
  );
};
