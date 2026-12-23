import type { SourceCheckDto } from "@inkspace/contracts";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { SourceBadge } from "@web/components/Icon/SourceBadge";
import { HOME, KIND_ITEMS, railItemClass } from "@web/components/Shell/navigation";
import { useLibrary } from "@web/library/context";
import { countFiles } from "@web/library/counts";
import { groupSources, type SourceGroup } from "@web/library/files";
import { formatCount } from "@web/library/format";
import path, { folderPath } from "@web/routes/path";
import type { FC, ReactNode } from "react";
import { Link, NavLink } from "react-router-dom";

const Count: FC<{ children: ReactNode }> = ({ children }) => (
  <span className="text-xs font-normal text-muted tabular-nums">{children}</span>
);

const FileCount: FC<{ checks: SourceCheckDto[]; kind?: Parameters<typeof countFiles>[1] }> = ({
  checks,
  kind,
}) => {
  const count = countFiles(checks, kind);
  return count && <Count>{`${formatCount(count.files)}${count.isComplete ? "" : "+"}`}</Count>;
};

const Trouble: FC = () => (
  <span role="img" aria-label="Unavailable" className="text-danger">
    <LineIcon name="alert" className="size-4" />
  </span>
);

const GroupItem: FC<{ group: SourceGroup }> = ({ group: { name, sources } }) => {
  const { troubles, checks } = useLibrary();
  const [source] = sources;
  if (!source) {
    return null;
  }
  const isAlone = sources.length === 1;
  const check = checks.get(source.id);
  const hasTrouble = sources.some(({ id }) => troubles.has(id));
  const content = (
    <>
      <SourceBadge kind={source.kind} size="medium" />
      <span className="min-w-0 flex-1 truncate" title={name}>
        {name}
      </span>
      {hasTrouble && <Trouble />}
      {!isAlone && <Count>{sources.length} Paths</Count>}
      {isAlone && !hasTrouble && <FileCount checks={check ? [check] : []} />}
    </>
  );
  // Several folders have no page of their own, but the page of the sources lists them.
  return isAlone ? (
    <NavLink to={folderPath({ sourceId: source.id, path: "" })} className={railItemClass}>
      {content}
    </NavLink>
  ) : (
    <Link to={path.sources} className="rail-item hover:bg-hover">
      {content}
    </Link>
  );
};

export const SideRail: FC = () => {
  const { sources, checks, openDialog } = useLibrary();
  return (
    <nav
      aria-label="Files"
      className="flex w-[232px] shrink-0 flex-col gap-0.5 overflow-y-auto px-2.5 py-3 max-md:hidden"
    >
      <button
        type="button"
        className="mb-3 flex h-[46px] shrink-0 items-center justify-center gap-3 rounded-xl border border-line bg-surface font-semibold shadow-sm hover:bg-hover"
        onClick={() => openDialog({ type: "create", kind: "document" })}
      >
        <LineIcon name="plus" />
        Create
      </button>
      <NavLink to={HOME.to} end className={railItemClass}>
        <LineIcon name={HOME.icon} />
        {HOME.label}
      </NavLink>
      {KIND_ITEMS.map(({ kind, to, label, icon }) => (
        <NavLink key={to} to={to} end className={railItemClass}>
          <LineIcon name={icon} />
          <span className="flex-1">{label}</span>
          <FileCount checks={[...checks.values()]} kind={kind} />
        </NavLink>
      ))}
      <div className="flex items-baseline justify-between px-2.5 pt-5 pb-1.5 text-xs">
        <h2 className="font-semibold tracking-wider text-muted uppercase">Sources</h2>
        <Link to={path.sources} className="font-medium text-accent-ink hover:underline">
          Manage
        </Link>
      </div>
      {groupSources(sources).map((group) => (
        <GroupItem key={group.id} group={group} />
      ))}
    </nav>
  );
};
