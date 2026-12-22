import type { DocumentKindDto } from "@inkspace/contracts";
import { LineIcon } from "@web/components/Icon/LineIcon";
import type { FC } from "react";

const COLORS: Record<DocumentKindDto, string> = {
  document: "text-document",
  spreadsheet: "text-spreadsheet",
  presentation: "text-presentation",
};

type EntryIconProps = {
  /** Without a kind it is a folder. */
  kind?: DocumentKindDto;
  className?: string;
};

export const EntryIcon: FC<EntryIconProps> = ({ kind, className = "size-5" }) => {
  if (!kind) {
    return <LineIcon name="folder" className={className} />;
  }
  return (
    <svg viewBox="0 0 24 24" className={`shrink-0 ${COLORS[kind]} ${className}`} aria-hidden="true">
      <path fill="currentColor" d="M5 2h10l5 5v14a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V3a1 1 0 0 1 1-1z" />
      <path fill="#fff" fillOpacity=".45" d="M15 2v4a1 1 0 0 0 1 1h4z" />
      <g fill="none" stroke="#fff" strokeWidth="1.6" strokeLinecap="round">
        {kind === "document" && <path d="M7 10h10M7 13.5h10M7 17h6" />}
        {kind === "spreadsheet" && <path d="M6.5 10h11M6.5 14h11M10.5 10v8" />}
        {kind === "presentation" && <rect x="6.5" y="10" width="11" height="7" rx="1" />}
      </g>
    </svg>
  );
};
