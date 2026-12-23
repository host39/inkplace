import { LineIcon } from "@web/components/Icon/LineIcon";
import { railItemClass, settingsItems } from "@web/components/Shell/navigation";
import path from "@web/routes/path";
import { useSession } from "@web/session/context";
import type { FC } from "react";
import { Link, NavLink } from "react-router-dom";

export const SettingsRail: FC = () => {
  const { user } = useSession();
  return (
    <nav
      aria-label="Settings"
      className="flex w-[232px] shrink-0 flex-col gap-0.5 px-2.5 py-3 max-md:hidden"
    >
      <Link to={path.home} className="rail-item hover:bg-hover">
        <LineIcon name="back" />
        Back to Files
      </Link>
      <h2 className="px-2.5 pt-5 pb-1.5 text-xs font-semibold tracking-wider text-muted uppercase">
        Settings
      </h2>
      {settingsItems(user.role).map(({ to, label, icon }) => (
        <NavLink key={to} to={to} end className={railItemClass}>
          <LineIcon name={icon} />
          {label}
        </NavLink>
      ))}
    </nav>
  );
};
