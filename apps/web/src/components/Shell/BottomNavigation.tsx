import { LineIcon } from "@web/components/Icon/LineIcon";
import { PHONE_ITEMS } from "@web/components/Shell/navigation";
import path from "@web/routes/path";
import type { FC } from "react";
import { NavLink } from "react-router-dom";

export const BottomNavigation: FC = () => (
  <nav
    aria-label="Main"
    className="flex border-t border-line bg-surface pb-[env(safe-area-inset-bottom)] md:hidden"
  >
    {PHONE_ITEMS.map(({ to, label, icon }) => (
      <NavLink
        key={to}
        to={to}
        end={to === path.home}
        className={({ isActive }) =>
          `flex h-[58px] flex-1 flex-col items-center justify-center gap-1 text-[11px] font-medium ${
            isActive ? "text-accent-ink" : "text-muted"
          }`
        }
      >
        <LineIcon name={icon} className="size-5" />
        {label}
      </NavLink>
    ))}
  </nav>
);
