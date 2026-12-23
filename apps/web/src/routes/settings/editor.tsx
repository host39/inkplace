import type { DocumentKindDto } from "@inkspace/contracts";
import { describeError } from "@web/api/client";
import { fetchEditorStatus } from "@web/api/routes/server";
import Button from "@web/components/Button/Button";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Notice } from "@web/components/Notice/Notice";
import { DefaultLoading } from "@web/components/Suspense/DefaultLoading";
import { useRemote } from "@web/hooks/useRemote";
import { EXTENSIONS, KIND_NAMES, KINDS } from "@web/library/files";
import type { FC } from "react";

const TypeRow: FC<{ label: string; extensions: string[] }> = ({ label, extensions }) => (
  <div className="flex justify-between gap-6 border-b border-line py-3">
    <dt className="shrink-0">{label}</dt>
    <dd className="text-right text-muted">
      {extensions.map((extension) => `.${extension}`).join(" ") || "None"}
    </dd>
  </div>
);

const Types: FC<{ title: string; extensions: string[] }> = ({ title, extensions }) => {
  const ofKind = (kind: DocumentKindDto) =>
    EXTENSIONS[kind].filter((extension) => extensions.includes(extension));
  return (
    <section>
      <h2 className="border-b border-line pb-2 font-semibold">{title}</h2>
      <dl className="text-[13px]">
        {KINDS.map((kind) => (
          <TypeRow key={kind} label={KIND_NAMES[kind].many} extensions={ofKind(kind)} />
        ))}
      </dl>
    </section>
  );
};

/** The document server. The operator sets it up, so this only shows how it is doing. */
const DocumentEditorPage: FC = () => {
  const { data, error, isLoading, reload } = useRemote("editor", fetchEditorStatus);
  return (
    <div className="flex flex-col gap-5">
      <PageTitle page="Document Editor" />
      <h1 className="page-heading max-md:hidden">Document Editor</h1>
      {!!error && <Notice tone="error">{describeError(error)}</Notice>}
      {!data && !error && <DefaultLoading />}
      {data && !data.isSetUp && (
        <Notice tone="info">
          This server has no document editor yet, so files can be stored and downloaded but not
          opened. The operator sets one up with <code>EDITOR_URL</code>.
        </Notice>
      )}
      {data?.isSetUp && (
        <>
          <div className="flex flex-wrap items-center gap-x-4 gap-y-3 rounded-xl border border-line px-4 py-3.5">
            <LineIcon name="server" className="size-5" />
            <div className="min-w-0 flex-1">
              <div className="font-semibold">Document Server</div>
              <div className="truncate font-mono text-xs text-muted">{data.address}</div>
            </div>
            {data.isConnected ? (
              <span className="pill bg-success-soft text-success">
                <LineIcon name="check" className="size-3.5" />
                Connected
              </span>
            ) : (
              <span className="pill bg-danger-soft text-danger">Unreachable</span>
            )}
            <Button variant="secondary" disabled={isLoading} onClick={reload}>
              {isLoading ? "Testing" : "Test"}
            </Button>
          </div>
          {data.isConnected && (
            <>
              <Types title="File Types to Edit" extensions={data.editable} />
              <Types title="File Types to View" extensions={data.viewable} />
              <p className="text-[13px] text-muted">
                Files are saved back in their original format. To edit a file that can only be
                viewed, save a copy in another format from the editor.
              </p>
            </>
          )}
        </>
      )}
    </div>
  );
};

export default DocumentEditorPage;
