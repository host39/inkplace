import type { DocumentKindDto } from "@inkspace/contracts";
import { LineIcon } from "@web/components/Icon/LineIcon";
import type { FC } from "react";

const COLUMNS = 5;
const ROWS = Array.from({ length: 9 }, (_, row) => row);
const CELLS = Array.from({ length: ROWS.length * COLUMNS }, (_, cell) => cell);

const SHAPES: Record<DocumentKindDto, FC> = {
  spreadsheet: () => (
    <div className="grid h-full grid-cols-5 grid-rows-9">
      {CELLS.map((cell) => (
        <span
          key={cell}
          className={`border-r border-b border-line ${cell < COLUMNS ? "bg-success-soft" : ""}`}
        />
      ))}
    </div>
  ),
  document: () => (
    <div className="mx-auto flex h-full w-3/4 flex-col gap-2 pt-5">
      <span className="mb-1 h-2 w-1/2 rounded-full bg-document/50" />
      {ROWS.map((row) => (
        <span key={row} className={`h-1 rounded-full bg-line ${row % 4 === 3 ? "w-2/3" : ""}`} />
      ))}
    </div>
  ),
  presentation: () => (
    <div className="flex h-full flex-col justify-end gap-2 p-5">
      <span className="h-[3px] w-8 bg-presentation" />
      <span className="h-2 w-1/2 rounded-full bg-line" />
      <span className="h-1 w-1/3 rounded-full bg-line" />
    </div>
  ),
};

type KindPreviewProps = {
  /** Without a kind it is a folder. */
  kind?: DocumentKindDto;
  className?: string;
};

/** A drawing of the type. Nothing in it comes from the file. */
export const KindPreview: FC<KindPreviewProps> = ({ kind, className = "" }) => {
  const Shape = kind && SHAPES[kind];
  return (
    <div
      aria-hidden="true"
      className={`overflow-hidden rounded-md border border-line bg-surface shadow-sm ${className}`}
    >
      {Shape ? (
        <Shape />
      ) : (
        <div className="flex h-full items-center justify-center text-muted">
          <LineIcon name="folder" className="size-12" />
        </div>
      )}
    </div>
  );
};
