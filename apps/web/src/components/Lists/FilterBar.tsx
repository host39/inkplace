import type { DocumentKindDto } from "@inkspace/contracts";
import { describeFilter } from "@web/api/routes/assistant";
import Button from "@web/components/Button/Button";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { KindChips } from "@web/components/Lists/KindChips";
import { Notice } from "@web/components/Notice/Notice";
import { useAction } from "@web/hooks/useAction";
import { useLibrary } from "@web/library/context";
import { describeSmartFilter, type SmartFilter, toSmartFilter } from "@web/library/smartFilter";
import { type FC, type ReactNode, useState } from "react";

type FilterBarProps = {
  kind: DocumentKindDto | undefined;
  onKind: (kind: DocumentKindDto | undefined) => void;
  /** What the assistant made out of a sentence, while it applies. */
  smart: SmartFilter | undefined;
  onSmart: (filter: SmartFilter | undefined) => void;
  /** More chips after the types, such as the sources. */
  children?: ReactNode;
};

type DescribeProps = {
  onFilter: (filter: SmartFilter) => void;
  onClose: () => void;
};

const Describe: FC<DescribeProps> = ({ onFilter, onClose }) => {
  const { assistant } = useLibrary();
  const [text, setText] = useState("");
  const { isRunning, error, run } = useAction();
  return (
    <form
      className="flex flex-col gap-2"
      onSubmit={(event) => {
        event.preventDefault();
        run(async () => onFilter(toSmartFilter(await describeFilter(text.trim()))));
      }}
      onKeyDown={(event) => {
        if (event.key === "Escape") {
          event.stopPropagation();
          onClose();
        }
      }}
    >
      <div className="flex gap-2 md:max-w-xl">
        <input
          // biome-ignore lint/a11y/noAutofocus: the person just asked for this box.
          autoFocus
          aria-label="Describe the files you want to see"
          placeholder="Spreadsheets about solar from last month"
          className="field-input min-w-0 flex-1 placeholder:text-muted"
          value={text}
          onChange={(event) => setText(event.target.value)}
        />
        <Button type="submit" className="sm:h-9" disabled={isRunning || !text.trim()}>
          {isRunning ? "Filtering" : "Filter"}
        </Button>
      </div>
      <p className="text-xs text-muted">
        {assistant?.model} reads this sentence and the names of your sources, but none of your
        files.
      </p>
      {error && <Notice tone="error">{error}</Notice>}
    </form>
  );
};

/** One row of chips that narrows a list. */
export const FilterBar: FC<FilterBarProps> = ({ kind, onKind, smart, onSmart, children }) => {
  const { assistant } = useLibrary();
  const [isDescribing, setIsDescribing] = useState(false);
  const description = smart && describeSmartFilter(smart);

  return (
    <div className="flex flex-col gap-3 max-md:order-first">
      <div className="-mx-4 flex items-center gap-2 overflow-x-auto px-4 [scrollbar-width:none] md:mx-0 md:flex-wrap md:px-0">
        <KindChips value={kind} onChange={onKind} />
        {children}
        {assistant && (
          <>
            {!children && <Divider />}
            <button
              type="button"
              aria-expanded={isDescribing}
              aria-label="Filter With AI"
              className="chip chip-ai max-md:order-first"
              onClick={() => setIsDescribing((current) => !current)}
            >
              <LineIcon name="spark" className="size-4" />
              <span className="max-md:hidden">Filter With AI</span>
            </button>
          </>
        )}
        {description && (
          <button
            type="button"
            className="chip chip-active"
            aria-label={`Remove Filter ${description}`}
            onClick={() => onSmart(undefined)}
          >
            {description}
            <LineIcon name="close" className="size-3.5" />
          </button>
        )}
      </div>
      {isDescribing && (
        <Describe
          onClose={() => setIsDescribing(false)}
          onFilter={(filter) => {
            setIsDescribing(false);
            onSmart(filter);
          }}
        />
      )}
    </div>
  );
};

export const Divider: FC = () => (
  <span aria-hidden="true" className="h-5 w-px shrink-0 bg-line max-md:hidden" />
);
