import type { SourceKindDto } from "@inkspace/contracts";
import type { FC } from "react";

const COLORS: Record<SourceKindDto, string> = {
  my_files: "bg-[#2443a6]",
  folder: "bg-[#5d6170]",
  nextcloud: "bg-[#0b6e84]",
  oxicloud: "bg-[#a04a12]",
};

type SourceBadgeProps = {
  source: { name: string; kind: SourceKindDto };
  /** `large` stands in a list of sources, the other one beside text. */
  size?: "small" | "large";
};

export const SourceBadge: FC<SourceBadgeProps> = ({ source, size = "small" }) => (
  <span
    aria-hidden="true"
    className={`inline-flex shrink-0 items-center justify-center font-semibold text-white ${
      COLORS[source.kind]
    } ${size === "large" ? "size-6 rounded-md text-xs" : "size-4 rounded text-[9px]"}`}
  >
    {source.name.charAt(0).toUpperCase()}
  </span>
);
