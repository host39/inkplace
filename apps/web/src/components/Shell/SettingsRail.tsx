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
      className="flex shrink-0 gap-0.5 px-2.5 py-3 max-md:overflow-x-auto max-md:border-b max-md:border-line md:w-[232px] md:flex-col"
    >
      <Link to={path.home} className="rail-item hover:bg-hover">
        <LineIcon name="back" />
        <span className="max-md:sr-only">Back to Files</span>
      </Link>
      <h2 className="px-2.5 pt-5 pb-1.5 text-xs font-medium tracking-wider text-muted uppercase max-md:sr-only">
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
