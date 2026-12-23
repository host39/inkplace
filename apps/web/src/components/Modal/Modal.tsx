import Button from "@web/components/Button/Button";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { SheetHandle } from "@web/components/Modal/SheetHandle";
import { type FC, type ReactNode, useEffect, useId, useRef } from "react";

type ModalProps = {
  title: string;
  onClose: () => void;
  children: ReactNode;
  /** The buttons at the bottom. */
  footer?: ReactNode;
  /** Makes the content a form. A child with `data-focus` gets the focus first. */
  onSubmit?: () => void;
  /** `wide` has room for columns. */
  size?: "normal" | "wide";
};

/** A dialog on large screens and a sheet at the bottom of a phone. */
export const Modal: FC<ModalProps> = ({
  title,
  onClose,
  children,
  footer,
  onSubmit,
  size = "normal",
}) => {
  const dialog = useRef<HTMLDialogElement>(null);
  const titleId = useId();

  useEffect(() => {
    const element = dialog.current;
    element?.showModal();
    // `autoFocus` comes too early, because nothing in a closed dialog takes the focus.
    element?.querySelector<HTMLElement>("[data-focus]")?.focus();
    return () => element?.close();
  }, []);

  const content = (
    <>
      <div className="min-h-0 overflow-y-auto px-5 pb-5">{children}</div>
      {footer && (
        <div className="flex justify-end gap-2 border-t border-line px-5 py-3.5 max-sm:*:flex-1">
          {footer}
        </div>
      )}
    </>
  );

  return (
    // biome-ignore lint/a11y/useKeyWithClickEvents: Escape closes a dialog by itself.
    <dialog
      ref={dialog}
      aria-labelledby={titleId}
      onCancel={(event) => {
        event.preventDefault();
        onClose();
      }}
      onClick={(event) => {
        if (event.target === dialog.current) {
          onClose();
        }
      }}
      className={`m-auto w-full overflow-hidden rounded-2xl bg-surface text-ink shadow-[0_18px_48px_rgb(0_0_0/0.28)] max-sm:mb-0 max-sm:max-w-none max-sm:rounded-b-none ${size === "wide" ? "max-w-[860px]" : "max-w-[600px]"}`}
    >
      <div className="flex max-h-[88dvh] flex-col">
        <SheetHandle className="mt-2 mb-0 sm:hidden" />
        <div className="flex items-center justify-between px-5 pt-4 pb-3 max-sm:pt-1.5">
          <h2 id={titleId} className="text-lg font-semibold">
            {title}
          </h2>
          <Button variant="icon" aria-label="Close" onClick={onClose}>
            <LineIcon name="close" />
          </Button>
        </div>
        {onSubmit ? (
          <form
            className="flex min-h-0 flex-col"
            onSubmit={(event) => {
              event.preventDefault();
              onSubmit();
            }}
          >
            {content}
          </form>
        ) : (
          content
        )}
      </div>
    </dialog>
  );
};
