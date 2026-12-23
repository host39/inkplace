import type { SourceKindDto } from "@inkspace/contracts";
import type { FC } from "react";

const COLORS: Record<SourceKindDto, string> = {
  my_files: "bg-storage",
  folder: "bg-[#5d6170]",
  nextcloud: "bg-[#0b6e84]",
  oxicloud: "bg-[#a04a12]",
};

const LETTERS: Record<SourceKindDto, string> = {
  my_files: "I",
  folder: "P",
  nextcloud: "N",
  oxicloud: "O",
};

const SIZES = {
  small: "size-3.5 rounded text-[8px]",
  medium: "size-4 rounded text-[9px]",
  large: "size-[22px] rounded-md text-xs",
  huge: "size-[30px] rounded-md text-base",
};

type SourceBadgeProps = {
  kind: SourceKindDto;
  /** `small` stands beside text, `medium` in the rail, the others in lists of sources. */
  size?: keyof typeof SIZES;
};

export const SourceBadge: FC<SourceBadgeProps> = ({ kind, size = "small" }) => (
  <span
    aria-hidden="true"
    className={`inline-flex shrink-0 items-center justify-center font-semibold text-white ${
      COLORS[kind]
    } ${SIZES[size]}`}
  >
    {LETTERS[kind]}
  </span>
);
