// The session token of RSAuth. Local storage keeps the person signed in across tabs and restarts,
// and an editor opened in a new tab needs it there.

const KEY = "inkspace.session";
const CHANGED = "inkspace:session";

export function readToken(): string | null {
  return localStorage.getItem(KEY);
}

export function storeToken(token: string): void {
  localStorage.setItem(KEY, token);
  window.dispatchEvent(new Event(CHANGED));
}

export function clearToken(): void {
  localStorage.removeItem(KEY);
  window.dispatchEvent(new Event(CHANGED));
}

/** Calls back when somebody signs in or out, in this tab or another one. */
export function subscribeToken(onChange: () => void): () => void {
  const onStorage = (event: StorageEvent) => {
    if (event.key === KEY || event.key === null) {
      onChange();
    }
  };
  window.addEventListener(CHANGED, onChange);
  window.addEventListener("storage", onStorage);
  return () => {
    window.removeEventListener(CHANGED, onChange);
    window.removeEventListener("storage", onStorage);
  };
}
