import { Key } from "@web/components/Icon/Key";
import { LineIcon, type LineIconName } from "@web/components/Icon/LineIcon";
import type { FC, ReactNode } from "react";

type MenuItemProps = {
  icon?: LineIconName;
  onSelect: () => void;
  children: ReactNode;
  isDanger?: boolean;
  /** The keys that do the same. */
  shortcut?: string;
};

export const MenuItem: FC<MenuItemProps> = ({
  icon,
  onSelect,
  children,
  isDanger = false,
  shortcut,
}) => (
  <button
    type="button"
    role="menuitem"
    className={`menu-item ${isDanger ? "text-danger" : ""}`}
    onClick={onSelect}
  >
    {icon && <LineIcon name={icon} className="size-4" />}
    {children}
    {shortcut && <Key className="ml-auto max-sm:hidden">{shortcut}</Key>}
  </button>
);
