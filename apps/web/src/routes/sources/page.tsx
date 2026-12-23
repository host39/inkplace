import type { SourceDto } from "@inkspace/contracts";
import Button from "@web/components/Button/Button";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { SourceBadge } from "@web/components/Icon/SourceBadge";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Menu } from "@web/components/Menu/Menu";
import { MenuItem } from "@web/components/Menu/MenuItem";
import { Notice } from "@web/components/Notice/Notice";
import { StatePill } from "@web/components/Sources/StatePill";
import { TroubleActions } from "@web/components/Sources/TroubleActions";
import { useAction } from "@web/hooks/useAction";
import { useLibrary } from "@web/library/context";
import { countFiles } from "@web/library/counts";
import { withoutScheme } from "@web/library/files";
import { formatCount, formatTime, formatWhen, formatWhenShort } from "@web/library/format";
import { folderPath } from "@web/routes/path";
import type { FC } from "react";
import { Link, useNavigate } from "react-router-dom";

/** `288`, `2,000+` or nothing. */
function useFileCount(source: SourceDto): string | undefined {
  const check = useLibrary().checks.get(source.id);
  const count = check && countFiles([check]);
  return count && `${formatCount(count.files)}${count.isComplete ? "" : "+"}`;
}

const SourceMenu: FC<{ source: SourceDto }> = ({ source }) => {
  const { openDialog } = useLibrary();
  const navigate = useNavigate();
  return (
    <Menu
      label={`Actions for ${source.name}`}
      trigger={<LineIcon name="more" />}
      triggerClassName="inline-flex size-9 items-center justify-center rounded-md hover:bg-hover sm:size-8"
    >
      <MenuItem
        icon="folder"
        onSelect={() => navigate(folderPath({ sourceId: source.id, path: "" }))}
      >
        Browse
      </MenuItem>
      {source.account && (
        <MenuItem
          icon="signOut"
          isDanger
          onSelect={() => openDialog({ type: "disconnect", source })}
        >
          Disconnect
        </MenuItem>
      )}
    </Menu>
  );
};

const SourceRow: FC<{ source: SourceDto }> = ({ source }) => {
  const check = useLibrary().checks.get(source.id);
  const files = useFileCount(source);
  return (
    <tr className="border-b border-line hover:bg-hover">
      <td className="table-cell">
        <span className="flex items-center gap-2.5">
          <SourceBadge kind={source.kind} size="large" />
          <Link
            to={folderPath({ sourceId: source.id, path: "" })}
            title={source.name}
            className="truncate font-medium hover:underline"
          >
            {source.name}
          </Link>
        </span>
      </td>
      <td className="table-cell">
        <span className="block truncate font-mono text-xs text-muted">
          {[source.address && withoutScheme(source.address), source.account]
            .filter(Boolean)
            .join(" · ")}
        </span>
      </td>
      <td className="table-cell max-lg:hidden">
        {source.isWritable ? "Read and Write" : "Read Only"}
      </td>
      <td className="table-cell text-right text-muted tabular-nums">
        {files ?? <span title="Unknown">–</span>}
      </td>
      <td className="table-cell">
        <StatePill source={source} />
      </td>
      <td className="table-cell text-muted max-lg:hidden">
        {check && formatWhen(check.checkedAt)}
      </td>
      <td className="table-cell">
        <SourceMenu source={source} />
      </td>
    </tr>
  );
};

const PhoneRow: FC<{ source: SourceDto }> = ({ source }) => {
  const { checks, troubles, openDialog } = useLibrary();
  const files = useFileCount(source);
  const since = checks.get(source.id)?.failingSince;
  const trouble = troubles.get(source.id);
  const about = [
    files && `${files} ${files === "1" ? "File" : "Files"}`,
    !source.isWritable && "Read Only",
    source.account,
  ].filter(Boolean);
  return (
    <li className="relative flex min-h-[61px] items-center gap-3 border-b border-line px-4 py-2">
      <SourceBadge kind={source.kind} size="huge" />
      <div className="min-w-0 flex-1">
        <Link
          to={folderPath({ sourceId: source.id, path: "" })}
          className="block truncate text-[15px] font-medium after:absolute after:inset-0"
        >
          {source.name}
        </Link>
        {trouble ? (
          <div className="text-xs text-danger">
            {trouble.code === "LOCKED" && "Locked"}
            {trouble.code !== "LOCKED" &&
              (since ? `Unreachable Since ${formatTime(since)}` : "Unreachable")}
          </div>
        ) : (
          <div className="truncate text-xs text-muted">{about.join(" · ")}</div>
        )}
      </div>
      {source.account && (
        <Button
          variant="icon"
          aria-label={`Disconnect ${source.name}`}
          className="relative z-[1] text-muted"
          onClick={() => openDialog({ type: "disconnect", source })}
        >
          <LineIcon name="signOut" className="size-4" />
        </Button>
      )}
      <LineIcon name="chevronRight" className="size-4" />
    </li>
  );
};

const Troubles: FC<{ check: () => void; isChecking: boolean }> = ({ check, isChecking }) => {
  const { sources, troubles, checks } = useLibrary();
  return sources.map((source) => {
    const trouble = troubles.get(source.id);
    if (!trouble) {
      return null;
    }
    const since = checks.get(source.id)?.failingSince;
    return (
      <Notice
        key={source.id}
        tone={trouble.code === "LOCKED" ? "warning" : "error"}
        actions={
          <TroubleActions code={trouble.code}>
            <Button variant="secondary" disabled={isChecking} onClick={check}>
              Try Again
            </Button>
          </TroubleActions>
        }
      >
        {trouble.code === "SOURCE_UNAVAILABLE" && (
          <span className="md:hidden">{source.name} is unreachable.</span>
        )}
        <span className={trouble.code === "SOURCE_UNAVAILABLE" ? "max-md:hidden" : ""}>
          <strong className="font-semibold">{source.name}: </strong>
          {trouble.code === "SOURCE_UNAVAILABLE" && since
            ? `It stopped answering ${describeSince(since)}. Its files come back as soon as it does.`
            : trouble.error}
        </span>
      </Notice>
    );
  });
};

/** `at 1:52 PM` today and `on 15 Dec` after that. */
function describeSince(iso: string): string {
  const day = formatWhenShort(iso);
  const isToday = day === "Today" || day.endsWith("Ago") || day === "Just Now";
  return isToday ? `at ${formatTime(iso)}` : day === "Yesterday" ? "yesterday" : `on ${day}`;
}

const SourcesPage: FC = () => {
  const { sources, checkAll, openDialog } = useLibrary();
  const { isRunning, error, run } = useAction();
  const check = () => {
    run(checkAll);
  };

  return (
    <div className="flex flex-col gap-3.5">
      <PageTitle page="Sources" />
      <div className="max-md:order-last">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <h1 className="page-heading max-md:sr-only">Sources</h1>
          <div className="flex gap-2 max-md:w-full max-md:*:flex-1">
            <Button variant="secondary" disabled={isRunning} onClick={check}>
              <LineIcon name="refresh" className="size-4" />
              {isRunning ? "Checking" : "Check All"}
            </Button>
            <Button onClick={() => openDialog({ type: "connect" })}>
              <LineIcon name="plus" className="size-4" />
              Add Source
            </Button>
          </div>
        </div>
        <p className="mt-1 text-[13px] text-muted max-md:mt-3">
          Inkspace shows files from these places side by side. Files stay where they are; edits save
          back to the same place.
        </p>
      </div>
      {error && <Notice tone="error">{error}</Notice>}
      <table className="w-full table-fixed border-collapse max-md:hidden" aria-label="Sources">
        <thead>
          <tr className="border-b border-line">
            <th className="table-head">Source</th>
            <th className="table-head w-[26%]">Address</th>
            <th className="table-head w-36 max-lg:hidden">Access</th>
            <th className="table-head w-20 text-right">Files</th>
            <th className="table-head w-36">Status</th>
            <th className="table-head w-36 max-lg:hidden">Last Checked</th>
            <th className="table-head w-14">
              <span className="sr-only">Actions</span>
            </th>
          </tr>
        </thead>
        <tbody>
          {sources.map((source) => (
            <SourceRow key={source.id} source={source} />
          ))}
        </tbody>
      </table>
      <Troubles check={check} isChecking={isRunning} />
      <ul aria-label="Sources" className="-mx-4 border-t border-line md:hidden">
        {sources.map((source) => (
          <PhoneRow key={source.id} source={source} />
        ))}
      </ul>
    </div>
  );
};

export default SourcesPage;
