import Button from "@web/components/Button/Button";
import { Notice } from "@web/components/Notice/Notice";
import { useAction } from "@web/hooks/useAction";
import { saveOnDevice } from "@web/library/download";
import { type FC, useState } from "react";

type RecoveryKeyProps = {
  value: string;
  isSaved: boolean;
  onSaved: (isSaved: boolean) => void;
};

/** Shows a recovery key the only time it can be seen. */
export const RecoveryKey: FC<RecoveryKeyProps> = ({ value, isSaved, onSaved }) => {
  const [isCopied, setIsCopied] = useState(false);
  const { error, run } = useAction();
  return (
    <div className="flex flex-col gap-4">
      <p>
        This key opens your files if you forget your password. Nobody can show it to you again, and
        without either of them your files are lost.
      </p>
      <output className="rounded-lg border border-line bg-canvas p-3.5 text-center font-mono text-[15px] leading-7 break-words select-all">
        {value}
      </output>
      <div className="flex flex-wrap gap-2">
        <Button
          variant="secondary"
          onClick={() => navigator.clipboard.writeText(value).then(() => setIsCopied(true))}
        >
          {isCopied ? "Copied" : "Copy"}
        </Button>
        <Button
          variant="secondary"
          onClick={() =>
            run(() =>
              saveOnDevice(
                new Blob([`Inkspace Recovery Key\n\n${value}\n`]),
                "Inkspace Recovery Key.txt"
              )
            )
          }
        >
          Download
        </Button>
      </div>
      {error && <Notice tone="error">{error}</Notice>}
      <label className="flex items-center gap-2.5">
        <input
          type="checkbox"
          className="size-4 accent-accent"
          checked={isSaved}
          onChange={(event) => onSaved(event.target.checked)}
        />
        I saved this key in a safe place.
      </label>
    </div>
  );
};
