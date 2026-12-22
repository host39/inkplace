// The open tabs of this browser share the key, so that a document in a new tab opens without
// another question. A channel only reaches pages of the same address, and stores nothing.

type Message =
  | { type: "ask"; userId: string }
  | { type: "key"; userId: string; key: string }
  | { type: "changed"; userId: string };

type Handlers = {
  /** The key for a new tab, when this one has it. */
  onAsk: (userId: string) => string | undefined;
  onKey: (userId: string, key: string) => void;
  /** Another tab changed the encryption of the account. */
  onChange: (userId: string) => void;
};

/** How long a new tab waits for the others. */
const ANSWER_MS = 300;

const channel = new BroadcastChannel("inkspace.vault");

export function announce(message: Message): void {
  channel.postMessage(message);
}

export function listen({ onAsk, onKey, onChange }: Handlers): void {
  channel.addEventListener("message", ({ data }: MessageEvent<Message>) => {
    if (data.type === "ask") {
      const key = onAsk(data.userId);
      if (key) {
        announce({ type: "key", userId: data.userId, key });
      }
    } else if (data.type === "key") {
      onKey(data.userId, data.key);
    } else {
      onChange(data.userId);
    }
  });
}

/** Asks the other tabs for the key of an account. */
export function askForKey(userId: string): Promise<string | undefined> {
  return new Promise((resolve) => {
    const finish = (key?: string) => {
      clearTimeout(timer);
      channel.removeEventListener("message", onMessage);
      resolve(key);
    };
    const onMessage = ({ data }: MessageEvent<Message>) => {
      if (data.type === "key" && data.userId === userId) {
        finish(data.key);
      }
    };
    const timer = setTimeout(finish, ANSWER_MS);
    channel.addEventListener("message", onMessage);
    announce({ type: "ask", userId });
  });
}
