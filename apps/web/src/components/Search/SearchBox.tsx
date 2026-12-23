import Button from "@web/components/Button/Button";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { LinkResult } from "@web/components/Search/LinkResult";
import { SearchPanel } from "@web/components/Search/SearchPanel";
import { useOpenLink } from "@web/components/Search/useOpenLink";
import { useDebounced } from "@web/hooks/useDebounced";
import { isLink } from "@web/library/files";
import { searchPath } from "@web/routes/path";
import { type FC, type RefObject, useState } from "react";
import { useNavigate } from "react-router-dom";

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
        className="flex h-9 items-center gap-2 rounded-full border border-transparent bg-hover px-3.5 focus-within:border-accent focus-within:bg-surface"
        onSubmit={(event) => {
          event.preventDefault();
          if (isLink(text)) {
            openLink();
          } else if (text.trim()) {
            navigate(searchPath(text.trim()));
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
        <div className="floating absolute top-full left-1/2 z-30 mt-1.5 max-h-[80dvh] w-[760px] max-w-[92vw] -translate-x-1/2 overflow-y-auto rounded-xl">
          {isLink(query) ? (
            <div className="p-2">
              <LinkResult url={query} link={link} onOpen={openLink} />
            </div>
          ) : (
            <SearchPanel query={query} onOpen={close} />
          )}
        </div>
      )}
    </search>
  );
};
