import { LineIcon, type LineIconName } from "@web/components/Icon/LineIcon";
import type { FC, ReactNode } from "react";

type MenuItemProps = {
  icon?: LineIconName;
  onSelect: () => void;
  children: ReactNode;
  isDanger?: boolean;
};

export const MenuItem: FC<MenuItemProps> = ({ icon, onSelect, children, isDanger = false }) => (
  <button
    type="button"
    role="menuitem"
    className={`menu-item ${isDanger ? "text-danger" : ""}`}
    onClick={onSelect}
  >
    {icon && <LineIcon name={icon} className="size-4" />}
    {children}
  </button>
);
