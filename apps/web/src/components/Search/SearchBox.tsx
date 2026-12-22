import { describeError } from "@web/api/client";
import Button from "@web/components/Button/Button";
import { EntryLink } from "@web/components/Files/EntryLink";
import { PlaceLabel } from "@web/components/Files/PlaceLabel";
import { EntryIcon } from "@web/components/Icon/EntryIcon";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { Notice } from "@web/components/Notice/Notice";
import { LinkResult } from "@web/components/Search/LinkResult";
import { SearchSummary } from "@web/components/Search/SearchSummary";
import { useOpenLink } from "@web/components/Search/useOpenLink";
import { useDebounced } from "@web/hooks/useDebounced";
import { isLink, parentPath } from "@web/library/files";
import { useDocuments } from "@web/library/useDocuments";
import path from "@web/routes/path";
import { type FC, type RefObject, useState } from "react";
import { useNavigate } from "react-router-dom";

/** What fits under the box. The page for search shows the rest. */
const RESULTS = 8;

const Results: FC<{ query: string; onOpen: () => void }> = ({ query, onOpen }) => {
  const { data, error } = useDocuments({ query, limit: RESULTS });
  if (error) {
    return <Notice tone="error">{describeError(error)}</Notice>;
  }
  if (!data) {
    return <p className="p-2 text-muted">Searching</p>;
  }
  return (
    <>
      <div className="px-2 py-1">
        <SearchSummary result={data} limit={RESULTS} />
      </div>
      <ul aria-label="Results">
        {data.documents.map((entry) => (
          <li
            key={`${entry.sourceId}/${entry.path}`}
            className="flex items-center gap-3 rounded-md px-2 py-1.5 focus-within:bg-hover hover:bg-hover"
          >
            <EntryIcon kind={entry.kind} />
            <div className="min-w-0">
              <EntryLink entry={entry} className="block text-[13px]" onOpen={onOpen} />
              <div className="text-xs text-muted">
                <PlaceLabel sourceId={entry.sourceId} path={parentPath(entry.path)} />
              </div>
            </div>
          </li>
        ))}
      </ul>
    </>
  );
};

/** Searches every source as people type, and opens links they paste. */
export const SearchBox: FC<{ inputRef: RefObject<HTMLInputElement | null> }> = ({ inputRef }) => {
  const navigate = useNavigate();
  const [text, setText] = useState("");
  const [isOpen, setIsOpen] = useState(false);
  const query = useDebounced(text.trim());
  const link = useOpenLink();

  const close = () => {
    setIsOpen(false);
    setText("");
  };

  const openLink = async () => {
    if (await link.open(text.trim())) {
      close();
    }
  };

  return (
    <search
      className="relative block"
      onBlur={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget)) {
          setIsOpen(false);
        }
      }}
      onKeyDown={(event) => {
        if (event.key === "Escape") {
          setIsOpen(false);
          inputRef.current?.blur();
        }
      }}
    >
      <form
        className="flex h-9 items-center gap-2 rounded-lg border border-transparent bg-canvas px-3 focus-within:border-accent focus-within:bg-surface"
        onSubmit={(event) => {
          event.preventDefault();
          if (isLink(text)) {
            openLink();
          } else if (text.trim()) {
            navigate(`${path.search}?${new URLSearchParams({ query: text.trim() })}`);
            close();
          }
        }}
      >
        <LineIcon name="search" className="size-4 text-muted" />
        <input
          ref={inputRef}
          aria-label="Search files or paste a link"
          className="min-w-0 flex-1 bg-transparent outline-none"
          value={text}
          onFocus={() => setIsOpen(true)}
          onChange={(event) => {
            setText(event.target.value);
            setIsOpen(true);
          }}
        />
        {text && (
          <Button variant="icon" aria-label="Clear" onClick={close}>
            <LineIcon name="close" className="size-4" />
          </Button>
        )}
      </form>
      {isOpen && query && (
        <div className="floating absolute inset-x-0 top-full z-30 mt-1.5 max-h-[70dvh] overflow-y-auto p-2">
          {isLink(query) ? (
            <LinkResult url={query} link={link} onOpen={openLink} />
          ) : (
            <Results query={query} onOpen={close} />
          )}
        </div>
      )}
    </search>
  );
};
