// Talks to the page of the editor for encrypted documents (`apps/api/browser-editor/host.js`). It
// has another origin, so it only ever gets the document that is open and never the key.

import type { DocumentKindDto } from "@inkspace/contracts";
import { refusal } from "@web/api/client";

export type EditorDocument = {
  name: string;
  extension: string;
  kind: DocumentKindDto;
  content: ArrayBuffer;
  canEdit: boolean;
  isDark: boolean;
  /** The name that comments and tracked changes carry. */
  person: string;
};

type Answer =
  | { type: "opened" }
  | { type: "changed" }
  | { type: "failed"; reason: string }
  | { type: "saved"; id: number; content: ArrayBuffer }
  | { type: "unsaved"; id: number; reason: string };

type Handlers = {
  onOpened: () => void;
  onChanged: () => void;
  onFailed: (reason: string) => void;
};

export type Editor = {
  /** The document as it is on screen now. */
  read: () => Promise<Blob>;
  close: () => void;
};

type Read = { resolve: (content: Blob) => void; reject: (reason: Error) => void };

const READY = "inkspace-editor-ready";
const READ_MS = 60_000;
const OPEN_MS = 120_000;
const PULSE_MS = 2000;
const MOST_UNANSWERED = 3;

const stopped = () =>
  refusal(
    "The editor stopped. Something in this document may be the reason, or what you changed last.",
    "EDITOR_SILENT"
  );

/** Hands `document` to the editor in `frame` as soon as its page is there. */
export function startEditor(
  frame: HTMLIFrameElement,
  address: string,
  document: EditorDocument,
  { onOpened, onChanged, onFailed }: Handlers
): Editor {
  const { origin } = new URL(address);
  const { port1: port, port2 } = new MessageChannel();
  const reads = new Map<number, Read>();
  let count = 0;
  let isGone = false;
  let hasStarted = false;

  const onReady = (event: MessageEvent) => {
    if (event.source === frame.contentWindow && event.origin === origin && event.data === READY) {
      window.removeEventListener("message", onReady);
      frame.contentWindow?.postMessage(null, origin, [port2, pulse.port2]);
      hasStarted = true;
      port.postMessage({ type: "open", ...document });
    }
  };
  window.addEventListener("message", onReady);
  const opening = setTimeout(() => onFailed("silent"), OPEN_MS);

  // A document can crash the process of the editor, and no browser tells. A second port asks
  // whether it is alive, even while the editor is busy.
  const pulse = new MessageChannel();
  let unanswered = 0;
  pulse.port1.onmessage = () => {
    unanswered = 0;
  };
  const beating = setInterval(() => {
    if (hasStarted && unanswered++ >= MOST_UNANSWERED) {
      clearInterval(beating);
      isGone = true;
      onFailed("gone");
      for (const { reject } of reads.values()) {
        reject(stopped());
      }
    }
    pulse.port1.postMessage(null);
  }, PULSE_MS);

  port.onmessage = ({ data }: MessageEvent<Answer>) => {
    switch (data.type) {
      case "opened":
        clearTimeout(opening);
        return onOpened();
      case "changed":
        return onChanged();
      case "failed":
        return onFailed(data.reason);
      case "saved":
        return reads.get(data.id)?.resolve(new Blob([data.content]));
      case "unsaved":
        return reads.get(data.id)?.reject(refusal("The editor could not save it.", data.reason));
    }
  };

  return {
    read: () => {
      const id = ++count;
      let timer: ReturnType<typeof setTimeout>;
      return new Promise<Blob>((resolve, reject) => {
        reads.set(id, { resolve, reject });
        timer = setTimeout(() => reject(stopped()), isGone ? 0 : READ_MS);
        port.postMessage({ type: "save", id });
      }).finally(() => {
        clearTimeout(timer);
        reads.delete(id);
      });
    },
    close: () => {
      clearTimeout(opening);
      clearInterval(beating);
      pulse.port1.close();
      window.removeEventListener("message", onReady);
      port.close();
    },
  };
}
