import type { OpenEditDto } from "@inkspace/contracts";
import { type FC, useEffect, useRef } from "react";

const FRAME = "document-editor";

/** The document server takes its token from a form post, which keeps it out of addresses and logs. */
export const EditorFrame: FC<{ opened: OpenEditDto; title: string }> = ({ opened, title }) => {
  const form = useRef<HTMLFormElement>(null);

  useEffect(() => {
    form.current?.submit();
  }, []);

  return (
    <>
      <form ref={form} action={opened.editorUrl} method="post" target={FRAME} hidden>
        <input type="hidden" name="access_token" value={opened.accessToken} />
        <input type="hidden" name="access_token_ttl" value={opened.accessTokenTtl} />
      </form>
      <iframe
        name={FRAME}
        title={title}
        allow="clipboard-read; clipboard-write; fullscreen"
        className="min-h-0 w-full flex-1 border-0"
      />
    </>
  );
};
