import { useLibrary } from "@web/library/context";
import { changePreferences, usePreferences } from "@web/preferences";
import path from "@web/routes/path";
import { useEffect, useRef } from "react";
import { useNavigate } from "react-router-dom";

/** How long the second key of a pair may take. */
const PAIR_MS = 1000;

function isTyping(target: EventTarget | null): boolean {
  return target instanceof HTMLElement && !!target.closest("input, textarea, select, dialog");
}

/** The keys that work on every page with files. The dialog for help lists them. */
export function useShortcuts(focusSearch: () => void): void {
  const navigate = useNavigate();
  const { openDialog } = useLibrary();
  const { view } = usePreferences();
  const goPressedAt = useRef(0);

  useEffect(() => {
    const actions: Record<string, () => void> = {
      "/": focusSearch,
      "?": () => openDialog({ type: "shortcuts" }),
      c: () => openDialog({ type: "create", kind: "document" }),
      v: () => changePreferences({ view: view === "list" ? "grid" : "list" }),
    };
    const pairs: Record<string, () => void> = {
      h: () => navigate(path.home),
      s: () => navigate(path.sources),
    };
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.ctrlKey || event.metaKey || event.altKey || isTyping(event.target)) {
        return;
      }
      if (event.key === "g") {
        goPressedAt.current = Date.now();
        return;
      }
      const isPair = Date.now() - goPressedAt.current < PAIR_MS;
      goPressedAt.current = 0;
      const action = (isPair ? pairs[event.key] : undefined) ?? actions[event.key];
      if (action) {
        event.preventDefault();
        action();
      }
    };
    document.addEventListener("keydown", onKeyDown);
    return () => document.removeEventListener("keydown", onKeyDown);
  }, [focusSearch, navigate, openDialog, view]);
}
