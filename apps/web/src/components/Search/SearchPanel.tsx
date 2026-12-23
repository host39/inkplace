import type { DocumentKindDto } from "@inkspace/contracts";
import { describeError } from "@web/api/client";
import { LineIcon, type LineIconName } from "@web/components/Icon/LineIcon";
import { FilterBar } from "@web/components/Lists/FilterBar";
import { Notice } from "@web/components/Notice/Notice";
import { AskAssistant } from "@web/components/Search/AskAssistant";
import { SearchResult } from "@web/components/Search/SearchResult";
import { describeResult } from "@web/components/Search/summary";
import { useLibrary } from "@web/library/context";
import { entryKey } from "@web/library/files";
import type { SmartFilter } from "@web/library/smartFilter";
import { useSearch } from "@web/library/useDocuments";
import { type FC, useState } from "react";

type SearchPanelProps = {
  query: string;
  /** After the person opened a file. */
  onOpen?: () => void;
};

type Tab = "results" | "ask";

const TABS: { tab: Tab; label: string; icon: LineIconName }[] = [
  { tab: "results", label: "Results", icon: "search" },
  { tab: "ask", label: "Ask AI", icon: "spark" },
];

const Results: FC<SearchPanelProps> = ({ query, onOpen }) => {
  const { findSource } = useLibrary();
  const [kind, setKind] = useState<DocumentKindDto>();
  const [smart, setSmart] = useState<SmartFilter>();
  const { changedAfter, changedBefore, sourceId, words } = smart ?? {};
  const text = [query, words].filter(Boolean).join(" ");
  const sources = sourceId ? [sourceId] : undefined;
  const { data, error } = useSearch(
    text ? { query: text, kind, sources, changedAfter, changedBefore } : undefined
  );

  return (
    <div className="flex flex-col gap-3">
      <div className="px-4 md:px-5">
        <FilterBar
          kind={kind}
          onKind={setKind}
          smart={smart}
          onSmart={(filter) => {
            setSmart(filter);
            if (filter) {
              setKind(filter.kind);
            }
          }}
        />
      </div>
      <p role="status" className="px-4 text-xs text-muted md:px-5">
        {data && describeResult(data, (source) => findSource(source.id)?.name ?? source.name)}
        {!data && text && !error && "Searching"}
        {!text && "Search looks at names and at what files say."}
      </p>
      {!!error && (
        <div className="px-4 md:px-5">
          <Notice tone="error">{describeError(error)}</Notice>
        </div>
      )}
      {data && data.hits.length > 0 && (
        <ul aria-label="Results" className="max-md:border-t max-md:border-line md:pb-2">
          {data.hits.map((hit) => (
            <SearchResult key={entryKey(hit.entry)} hit={hit} onOpen={onOpen} />
          ))}
        </ul>
      )}
    </div>
  );
};

/** What a search finds, and questions about it for the assistant. */
export const SearchPanel: FC<SearchPanelProps> = ({ query, onOpen }) => {
  const { assistant } = useLibrary();
  const [tab, setTab] = useState<Tab>("results");
  if (!assistant) {
    return (
      <div className="pt-3.5">
        <Results query={query} onOpen={onOpen} />
      </div>
    );
  }
  return (
    <>
      <div role="tablist" aria-label="Search" className="flex gap-6 border-b border-line px-5">
        {TABS.map((option) => (
          <button
            key={option.tab}
            type="button"
            role="tab"
            aria-selected={option.tab === tab}
            className={`-mb-px flex h-[42px] items-center gap-2 border-b-2 px-0.5 text-[13px] font-medium ${
              option.tab === tab ? "border-accent" : "border-transparent text-muted"
            }`}
            onClick={() => setTab(option.tab)}
          >
            <LineIcon name={option.icon} className="size-4" />
            {option.label}
          </button>
        ))}
      </div>
      {/* Both stay, so going back to an answer does not ask again. */}
      <div role="tabpanel" aria-label="Results" hidden={tab !== "results"} className="pt-3">
        <Results query={query} onOpen={onOpen} />
      </div>
      <div role="tabpanel" aria-label="Ask AI" hidden={tab !== "ask"}>
        <AskAssistant onOpen={onOpen} />
      </div>
    </>
  );
};
