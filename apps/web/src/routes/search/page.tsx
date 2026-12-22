import type { DocumentKindDto } from "@inkspace/contracts";
import { describeError } from "@web/api/client";
import { FileList } from "@web/components/Files/FileList";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Chips } from "@web/components/Lists/Chips";
import { Notice } from "@web/components/Notice/Notice";
import { LinkResult } from "@web/components/Search/LinkResult";
import { SearchSummary } from "@web/components/Search/SearchSummary";
import { useOpenLink } from "@web/components/Search/useOpenLink";
import { DefaultLoading } from "@web/components/Suspense/DefaultLoading";
import { useDebounced } from "@web/hooks/useDebounced";
import { isLink, KIND_NAMES, KINDS } from "@web/library/files";
import { useDocuments } from "@web/library/useDocuments";
import { readHash, searchPath } from "@web/routes/path";
import { type FC, useState } from "react";
import { useLocation, useNavigate } from "react-router-dom";

const SearchPage: FC = () => {
  const { hash } = useLocation();
  const navigate = useNavigate();
  const [kind, setKind] = useState<DocumentKindDto>();
  const text = readHash(hash).get("query") ?? "";
  const query = useDebounced(text.trim());
  const hasLink = isLink(query);
  const link = useOpenLink();
  const { data, error } = useDocuments(query && !hasLink ? { query, kind } : undefined);

  return (
    <div className="flex flex-col gap-4">
      <PageTitle page="Search" />
      <h1 className="page-heading max-md:sr-only">Search</h1>
      <label className="flex h-11 items-center gap-2.5 rounded-lg border border-line px-3 focus-within:border-accent md:max-w-xl">
        <LineIcon name="search" className="size-[18px] text-muted" />
        <input
          // biome-ignore lint/a11y/noAutofocus: people come to this page to type.
          autoFocus
          aria-label="Search files or paste a link"
          placeholder="Search files or paste a link"
          className="min-w-0 flex-1 bg-transparent text-base outline-none placeholder:text-muted"
          value={text}
          onKeyDown={(event) => {
            if (event.key === "Enter" && isLink(text)) {
              link.open(text.trim());
            }
          }}
          onChange={(event) => navigate(searchPath(event.target.value), { replace: true })}
        />
      </label>
      {hasLink ? (
        <LinkResult url={query} link={link} onOpen={() => link.open(query)} />
      ) : (
        <div className="-mx-4 flex overflow-x-auto px-4 md:mx-0 md:px-0">
          <Chips
            label="Type"
            hasAll
            value={kind}
            options={KINDS.map((option) => ({ value: option, label: KIND_NAMES[option].many }))}
            onChange={setKind}
          />
        </div>
      )}
      {!!error && <Notice tone="error">{describeError(error)}</Notice>}
      {data && <SearchSummary result={data} />}
      {data && data.documents.length > 0 && (
        <FileList label="Results" entries={data.documents} showsPlace />
      )}
      {query && !hasLink && !data && !error && <DefaultLoading label="Searching" />}
    </div>
  );
};

export default SearchPage;
