import type { SourceDto, SourceKindDto } from "@inkspace/contracts";
import { describeError } from "@web/api/client";
import { fetchConnections, fetchServers } from "@web/api/routes/connections";
import Button from "@web/components/Button/Button";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { SourceBadge } from "@web/components/Icon/SourceBadge";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Menu } from "@web/components/Menu/Menu";
import { MenuItem } from "@web/components/Menu/MenuItem";
import { Notice } from "@web/components/Notice/Notice";
import { SourceTroubles } from "@web/components/Sources/SourceTroubles";
import { useRemote } from "@web/hooks/useRemote";
import { useLibrary } from "@web/library/context";
import { useDocuments } from "@web/library/useDocuments";
import { folderPath } from "@web/routes/path";
import type { FC } from "react";
import { Link } from "react-router-dom";

const KIND_LABELS: Record<SourceKindDto, string> = {
  my_files: "Stored in Inkspace",
  folder: "Folder on the Server",
  nextcloud: "Nextcloud",
  oxicloud: "OxiCloud",
};

type SourceState = "checking" | "connected" | "locked" | "unavailable";

const StatePill: FC<{ state: SourceState }> = ({ state }) => {
  if (state === "checking") {
    return <span className="pill bg-hover text-muted">Checking</span>;
  }
  if (state === "locked") {
    return <span className="pill bg-warning-soft text-warning">Locked</span>;
  }
  return state === "connected" ? (
    <span className="pill bg-success-soft text-success">Connected</span>
  ) : (
    <span className="pill bg-danger-soft text-danger">Unavailable</span>
  );
};

type SourceRowProps = {
  source: SourceDto;
  state: SourceState;
  /** Whose account on which server, for connected accounts. */
  account?: string;
};

const SourceRow: FC<SourceRowProps> = ({ source, state, account }) => {
  const { openDialog } = useLibrary();
  return (
    <li className="flex min-h-[60px] items-center gap-3 border-b border-line py-2">
      <SourceBadge source={source} size="large" />
      <div className="min-w-0 flex-1">
        <Link
          to={folderPath({ sourceId: source.id, path: "" })}
          className="font-medium hover:underline"
        >
          {source.name}
        </Link>
        <div className="truncate text-xs text-muted">{account ?? KIND_LABELS[source.kind]}</div>
      </div>
      <span className="text-[13px] text-muted max-sm:hidden">
        {source.isWritable ? "Read and Write" : "Read Only"}
      </span>
      <span className="flex w-24 justify-end sm:justify-start">
        <StatePill state={state} />
      </span>
      <span className="flex size-9 *:flex-1 sm:size-8">
        {account && (
          <Menu
            label={`Actions for ${source.name}`}
            trigger={<LineIcon name="more" />}
            triggerClassName="inline-flex size-full items-center justify-center rounded-md hover:bg-hover"
          >
            <MenuItem isDanger onSelect={() => openDialog({ type: "disconnect", source })}>
              Disconnect
            </MenuItem>
          </Menu>
        )}
      </span>
    </li>
  );
};

/** The accounts of the person by source, as `ann · cloud.example.com`. */
function useAccounts(): { accounts: Map<string, string>; error?: unknown } {
  const { revision } = useLibrary();
  const { data, error } = useRemote(
    "accounts",
    async (signal) => {
      const [servers, connections] = await Promise.all([
        fetchServers(signal),
        fetchConnections(signal),
      ]);
      return new Map(
        connections.map((connection) => {
          const server = servers.find((candidate) => candidate.id === connection.serverId);
          const host = server && new URL(server.url).host;
          return [connection.id, [connection.accountName, host].filter(Boolean).join(" · ")];
        })
      );
    },
    revision
  );
  return { accounts: data ?? new Map(), error };
}

const SourcesPage: FC = () => {
  const { sources, refresh, openDialog } = useLibrary();
  const { accounts, error: accountsError } = useAccounts();
  // The smallest list there is still asks every source.
  const { data, error, isLoading } = useDocuments({ limit: 1 });
  const failure = error ?? accountsError;

  const stateOf = (source: SourceDto): SourceState => {
    const status = data?.sources.find((candidate) => candidate.source.id === source.id);
    if (!status || isLoading) {
      return "checking";
    }
    if (status.code === "LOCKED") {
      return "locked";
    }
    return status.error ? "unavailable" : "connected";
  };

  return (
    <div className="flex flex-col gap-4">
      <PageTitle page="Sources" />
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h1 className="page-heading">Sources</h1>
        <div className="flex gap-2">
          <Button variant="secondary" disabled={isLoading} onClick={refresh}>
            <LineIcon name="refresh" className="size-4" />
            Check All
          </Button>
          <Button onClick={() => openDialog({ type: "connect" })}>
            <LineIcon name="plus" className="size-4" />
            Add Source
          </Button>
        </div>
      </div>
      {!!failure && <Notice tone="error">{describeError(failure)}</Notice>}
      {data && !isLoading && <SourceTroubles statuses={data.sources} onRetry={refresh} />}
      <ul aria-label="Sources" className="border-t border-line">
        {sources.map((source) => (
          <SourceRow
            key={source.id}
            source={source}
            state={error ? "unavailable" : stateOf(source)}
            account={accounts.get(source.id)}
          />
        ))}
      </ul>
    </div>
  );
};

export default SourcesPage;
