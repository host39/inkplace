import { LineIcon } from "@web/components/Icon/LineIcon";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { LinkResult } from "@web/components/Search/LinkResult";
import { SearchPanel } from "@web/components/Search/SearchPanel";
import { useOpenLink } from "@web/components/Search/useOpenLink";
import { useDebounced } from "@web/hooks/useDebounced";
import { isLink } from "@web/library/files";
import { readHash, searchPath } from "@web/routes/path";
import type { FC } from "react";
import { useLocation, useNavigate } from "react-router-dom";

const SearchPage: FC = () => {
  const { hash } = useLocation();
  const navigate = useNavigate();
  const text = readHash(hash).get("query") ?? "";
  const query = useDebounced(text.trim());
  const link = useOpenLink();

  return (
    <div className="flex flex-col gap-4 max-md:gap-1 max-md:pt-2.5">
      <PageTitle page="Search" />
      <h1 className="page-heading max-md:sr-only">Search</h1>
      <label className="flex h-11 shrink-0 items-center gap-2.5 rounded-lg border border-line px-3 focus-within:border-accent md:max-w-xl">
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
      {isLink(query) ? (
        <LinkResult url={query} link={link} onOpen={() => link.open(query)} />
      ) : (
        <div className="-mx-4 md:-mx-5">
          <SearchPanel query={query} />
        </div>
      )}
    </div>
  );
};

export default SearchPage;
