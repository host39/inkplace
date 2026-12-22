import { LineIcon } from "@web/components/Icon/LineIcon";
import { SourceBadge } from "@web/components/Icon/SourceBadge";
import { RAIL_ITEMS, railItemClass } from "@web/components/Shell/navigation";
import { useLibrary } from "@web/library/context";
import path, { folderPath } from "@web/routes/path";
import type { FC } from "react";
import { Link, NavLink } from "react-router-dom";

export const SideRail: FC = () => {
  const { sources, troubles, openDialog } = useLibrary();
  return (
    <nav
      aria-label="Files"
      className="flex w-[232px] shrink-0 flex-col gap-0.5 overflow-y-auto px-2.5 py-3 max-md:hidden"
    >
      <button
        type="button"
        className="mb-3 flex h-11 items-center gap-2.5 self-start rounded-xl border border-line bg-surface px-4 font-semibold shadow-sm hover:bg-accent-soft"
        onClick={() => openDialog({ type: "create", kind: "document" })}
      >
        <LineIcon name="plus" />
        Create
      </button>
      {RAIL_ITEMS.map(({ to, label, icon }) => (
        <NavLink key={to} to={to} end className={railItemClass}>
          <LineIcon name={icon} />
          {label}
        </NavLink>
      ))}
      <div className="flex justify-between px-2.5 pt-5 pb-1.5 text-xs">
        <h2 className="font-medium tracking-wider text-muted uppercase">Sources</h2>
        <Link to={path.sources} className="font-medium text-accent-ink hover:underline">
          Manage
        </Link>
      </div>
      {sources.map((source) => (
        <NavLink
          key={source.id}
          to={folderPath({ sourceId: source.id, path: "" })}
          className={railItemClass}
        >
          <SourceBadge source={source} />
          <span className="min-w-0 flex-1 truncate">{source.name}</span>
          {troubles.has(source.id) && (
            <span role="img" aria-label="Unavailable" className="text-danger">
              <LineIcon name="alert" className="size-4" />
            </span>
          )}
        </NavLink>
      ))}
    </nav>
  );
};
