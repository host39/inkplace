import type { DocumentKindDto } from "@inkspace/contracts";
import { EntryIcon } from "@web/components/Icon/EntryIcon";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { useLibrary } from "@web/library/context";
import { KIND_NAMES, KINDS } from "@web/library/files";
import type { FC } from "react";

const COLORS: Record<DocumentKindDto, string> = {
  document: "bg-document",
  spreadsheet: "bg-spreadsheet",
  presentation: "bg-presentation",
};

const TILE = "flex h-28 w-[156px] items-center justify-center rounded-lg border bg-surface";

export const StartNew: FC = () => {
  const { openDialog } = useLibrary();
  return (
    <section className="rounded-xl bg-canvas px-5 py-[18px] max-md:hidden">
      <h2 className="mb-3 text-[15px] font-semibold">Start New</h2>
      <div className="flex flex-wrap gap-[18px]">
        {KINDS.map((kind) => (
          <button
            key={kind}
            type="button"
            className="group text-left text-[13px] font-medium"
            onClick={() => openDialog({ type: "create", kind })}
          >
            <span className={`${TILE} border-line group-hover:border-accent`}>
              <span
                className={`flex size-12 items-center justify-center rounded-[10px] text-white ${COLORS[kind]}`}
              >
                <LineIcon name="plus" className="size-6" />
              </span>
            </span>
            <span className="mt-2.5 flex items-center gap-1.5">
              <EntryIcon kind={kind} className="size-4" />
              Blank {KIND_NAMES[kind].one}
            </span>
          </button>
        ))}
        <button
          type="button"
          className="group text-left text-[13px] font-medium"
          onClick={() => openDialog({ type: "upload" })}
        >
          <span className={`${TILE} border-dashed border-line group-hover:border-accent`}>
            <LineIcon name="upload" className="size-7 text-muted" />
          </span>
          <span className="mt-2.5 flex items-center gap-1.5">
            <LineIcon name="upload" className="size-4" />
            Upload Files
          </span>
        </button>
      </div>
    </section>
  );
};
