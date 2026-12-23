import type { SearchHitDto } from "@inkspace/contracts";
import { EntryLink } from "@web/components/Files/EntryLink";
import { PlaceLabel } from "@web/components/Files/PlaceLabel";
import { EntryIcon } from "@web/components/Icon/EntryIcon";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { parentPath } from "@web/library/files";
import { formatWhenShort } from "@web/library/format";
import type { FC } from "react";

type SearchResultProps = {
  hit: SearchHitDto;
  onOpen?: () => void;
};

export const SearchResult: FC<SearchResultProps> = ({ hit: { entry, snippet }, onOpen }) => {
  const date = entry.openedAt ?? entry.modifiedAt;
  return (
    <li className="relative flex min-h-[60px] items-center gap-3 px-4 py-2 focus-within:bg-hover hover:bg-hover max-md:border-b max-md:border-line md:items-start md:px-5">
      <EntryIcon kind={entry.kind} className="size-7 md:mt-0.5 md:size-[22px]" />
      <div className="min-w-0 flex-1">
        <EntryLink
          entry={entry}
          className="block text-[15px] after:absolute after:inset-0 md:text-sm"
          onOpen={onOpen}
        />
        {snippet && (
          <p className="truncate text-[13px] text-muted max-md:text-xs">
            …{snippet.before}
            <strong className="font-semibold text-ink">{snippet.matched}</strong>
            {snippet.after.replace(/[\s.…]+$/, "")}…
          </p>
        )}
        <div className="mt-0.5 text-xs text-muted">
          <PlaceLabel sourceId={entry.sourceId} path={parentPath(entry.path)} />
        </div>
      </div>
      <div className="flex shrink-0 flex-col items-end gap-0.5 text-xs text-muted">
        {date && formatWhenShort(date)}
        {!entry.canWrite && (
          <span role="img" aria-label="View Only">
            <LineIcon name="eye" className="size-3.5" />
          </span>
        )}
      </div>
    </li>
  );
};
