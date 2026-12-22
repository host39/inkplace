import { type FC, type KeyboardEvent, type ReactNode, useEffect, useRef, useState } from "react";

type MenuProps = {
  label: string;
  /** What the button shows. */
  trigger: ReactNode;
  triggerClassName: string;
  children: ReactNode;
};

/** A button with a list of actions under it. Its children carry `role="menuitem"`. */
export const Menu: FC<MenuProps> = ({ label, trigger, triggerClassName, children }) => {
  const [isOpen, setIsOpen] = useState(false);
  const root = useRef<HTMLDivElement>(null);
  const button = useRef<HTMLButtonElement>(null);

  const items = () =>
    Array.from(root.current?.querySelectorAll<HTMLElement>('[role^="menuitem"]') ?? []);

  useEffect(() => {
    if (!isOpen) {
      return;
    }
    root.current?.querySelector<HTMLElement>('[role^="menuitem"]')?.focus();
    const onPointerDown = (event: PointerEvent) => {
      if (!root.current?.contains(event.target as Node)) {
        setIsOpen(false);
      }
    };
    document.addEventListener("pointerdown", onPointerDown);
    return () => document.removeEventListener("pointerdown", onPointerDown);
  }, [isOpen]);

  const onKeyDown = (event: KeyboardEvent) => {
    if (!isOpen) {
      return;
    }
    // The list of files behind it listens to the same keys.
    event.stopPropagation();
    if (event.key === "Escape") {
      event.preventDefault();
      setIsOpen(false);
      button.current?.focus();
      return;
    }
    const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (step) {
      event.preventDefault();
      const all = items();
      const next = all.indexOf(document.activeElement as HTMLElement) + step;
      all[(next + all.length) % all.length]?.focus();
    }
  };

  return (
    // biome-ignore lint/a11y/noStaticElementInteractions: it only handles keys of the menu inside.
    <div ref={root} className="relative" onKeyDown={onKeyDown}>
      <button
        ref={button}
        type="button"
        aria-label={label}
        aria-haspopup="menu"
        aria-expanded={isOpen}
        className={triggerClassName}
        onClick={() => setIsOpen((open) => !open)}
      >
        {trigger}
      </button>
      {isOpen && (
        // biome-ignore lint/a11y/useKeyWithClickEvents: Enter on an item is a click.
        <div
          role="menu"
          aria-label={label}
          tabIndex={-1}
          className="floating absolute top-full right-0 z-30 mt-1 min-w-44 p-1.5"
          onClick={() => setIsOpen(false)}
        >
          {children}
        </div>
      )}
    </div>
  );
};
