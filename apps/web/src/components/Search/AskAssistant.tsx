import type { AnswerDto } from "@inkspace/contracts";
import { describeError } from "@web/api/client";
import { askAssistant } from "@web/api/routes/assistant";
import { EntryLink } from "@web/components/Files/EntryLink";
import { EntryIcon } from "@web/components/Icon/EntryIcon";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { Notice } from "@web/components/Notice/Notice";
import { describeAnswer } from "@web/components/Search/summary";
import { useLibrary } from "@web/library/context";
import { entryKey } from "@web/library/files";
import { splitBold } from "@web/library/text";
import { type FC, useEffect, useRef, useState } from "react";

type Exchange = {
  id: string;
  question: string;
  answer?: AnswerDto;
  error?: string;
};

const Answer: FC<{ answer: AnswerDto; onOpen?: () => void }> = ({ answer, onOpen }) => {
  const { findSource } = useLibrary();
  return (
    <div className="flex min-w-0 flex-col gap-2.5">
      <p className="whitespace-pre-wrap break-words">
        {splitBold(answer.text).map(({ at, text, isBold }) =>
          isBold ? (
            <strong key={at} className="font-semibold">
              {text}
            </strong>
          ) : (
            text
          )
        )}
      </p>
      {answer.documents.length > 0 && (
        <ul aria-label="Files of the Answer" className="flex flex-wrap gap-2">
          {answer.documents.map((entry) => (
            <li key={entryKey(entry)} className="chip relative max-w-full">
              <EntryIcon kind={entry.kind} className="size-4" />
              <EntryLink entry={entry} className="after:absolute after:inset-0" onOpen={onOpen} />
            </li>
          ))}
        </ul>
      )}
      <p className="text-xs text-muted">
        {describeAnswer(answer.sources, (source) => findSource(source.id)?.name ?? source.name)}
      </p>
    </div>
  );
};

/** Questions about what the files say. Every question stands alone. */
export const AskAssistant: FC<{ onOpen?: () => void }> = ({ onOpen }) => {
  const { assistant } = useLibrary();
  const [exchanges, setExchanges] = useState<Exchange[]>([]);
  const [text, setText] = useState("");
  const end = useRef<HTMLDivElement>(null);
  const isAsking = exchanges.some(({ answer, error }) => !answer && !error);

  useEffect(() => {
    if (exchanges.length > 0) {
      end.current?.scrollIntoView({ block: "nearest" });
    }
  }, [exchanges]);

  const ask = async () => {
    const question = text.trim();
    if (!question || isAsking) {
      return;
    }
    const id = crypto.randomUUID();
    const settle = (result: Partial<Exchange>) =>
      setExchanges((all) =>
        all.map((exchange) => (exchange.id === id ? { ...exchange, ...result } : exchange))
      );
    setText("");
    setExchanges((all) => [...all, { id, question }]);
    try {
      settle({ answer: await askAssistant(question) });
    } catch (error) {
      settle({ error: describeError(error) });
    }
  };

  return (
    <div className="flex flex-col gap-4 p-4 md:p-5">
      {exchanges.length === 0 && (
        <p className="text-[13px] text-muted">
          Ask about what your files say. Inkspace picks passages that fit the question and sends
          them to {assistant?.model}. Encrypted files are never sent. Answers can be wrong, so check
          them in the file.
        </p>
      )}
      <div aria-live="polite" className="flex flex-col gap-4 empty:hidden">
        {exchanges.map(({ id, question, answer, error }) => (
          <div key={id} className="flex flex-col gap-3">
            <p className="max-w-[85%] self-end rounded-xl rounded-br-sm bg-accent-soft px-3.5 py-2.5 break-words">
              {question}
            </p>
            <div className="flex gap-2.5">
              <span className="flex size-6 shrink-0 items-center justify-center rounded-full bg-accent-soft text-accent-ink max-md:hidden">
                <LineIcon name="spark" className="size-4" />
              </span>
              {answer && <Answer answer={answer} onOpen={onOpen} />}
              {error && <Notice tone="error">{error}</Notice>}
              {!answer && !error && <p className="text-muted">Reading your files</p>}
            </div>
          </div>
        ))}
        <div ref={end} />
      </div>
      <form
        className="flex h-12 items-center gap-2 rounded-xl border border-line pr-2 pl-3.5 focus-within:border-accent md:h-11"
        onSubmit={(event) => {
          event.preventDefault();
          ask();
        }}
      >
        <input
          aria-label="Ask about your files"
          placeholder="Ask about your files"
          className="min-w-0 flex-1 bg-transparent text-base outline-none placeholder:text-muted md:text-sm"
          value={text}
          onChange={(event) => setText(event.target.value)}
        />
        <button
          type="submit"
          aria-label="Ask"
          disabled={isAsking || !text.trim()}
          className="flex size-8 items-center justify-center rounded-md bg-accent text-on-accent hover:bg-accent-hover disabled:opacity-60"
        >
          <LineIcon name="chevronRight" className="size-4" />
        </button>
      </form>
    </div>
  );
};
