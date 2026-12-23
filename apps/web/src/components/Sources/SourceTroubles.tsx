import type { SourceStatusDto } from "@inkspace/contracts";
import Button from "@web/components/Button/Button";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { Notice } from "@web/components/Notice/Notice";
import { TroubleActions } from "@web/components/Sources/TroubleActions";
import { useLibrary } from "@web/library/context";
import { sourceName } from "@web/library/files";
import { folderPath } from "@web/routes/path";
import type { FC } from "react";
import { useNavigate } from "react-router-dom";

type SourceTroublesProps = {
  statuses: SourceStatusDto[];
  onRetry: () => void;
};

/** Names the sources that give no files right now. The rest of the list works without them. */
export const SourceTroubles: FC<SourceTroublesProps> = ({ statuses, onRetry }) => {
  const { findSource } = useLibrary();
  const navigate = useNavigate();
  const failed = statuses.filter((status) => status.error);
  const others = failed.length < statuses.length;
  return failed.map(({ source: { id }, code, error }) => {
    const name = sourceName(findSource(id));
    const actions = (
      <>
        <Button
          variant="secondary"
          className="max-md:hidden"
          onClick={() => navigate(folderPath({ sourceId: id, path: "" }))}
        >
          View Source
        </Button>
        <TroubleActions code={code}>
          <Button variant="secondary" className="max-md:hidden" onClick={onRetry}>
            <LineIcon name="refresh" className="size-4" />
            Retry
          </Button>
        </TroubleActions>
      </>
    );
    return (
      <Notice key={id} tone="warning" actions={actions}>
        {code === "SOURCE_UNAVAILABLE" ? (
          <>
            <strong className="font-semibold">{name} Is Unreachable.</strong>
            <span className="max-md:hidden">
              {" "}
              Its files stay listed but can't open until it reconnects.
              {others && " Every other source is working."}
            </span>
            {others && <span className="md:hidden"> Other sources work.</span>}
          </>
        ) : (
          <>
            <strong className="font-semibold">{name}: </strong>
            {error}
          </>
        )}
      </Notice>
    );
  });
};
