import type { DocumentKindDto } from "@inkspace/contracts";
import { Chips } from "@web/components/Lists/Chips";
import { KIND_NAMES, KINDS } from "@web/library/files";
import type { FC } from "react";

const OPTIONS = KINDS.map((kind) => ({ value: kind, label: KIND_NAMES[kind].many }));

type KindChipsProps = {
  value: DocumentKindDto | undefined;
  onChange: (kind: DocumentKindDto | undefined) => void;
};

export const KindChips: FC<KindChipsProps> = (choice) => (
  <Chips label="Type" hasAll options={OPTIONS} {...choice} />
);
