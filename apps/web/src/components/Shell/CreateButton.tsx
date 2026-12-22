import { LineIcon } from "@web/components/Icon/LineIcon";
import { useLibrary } from "@web/library/context";
import type { FC } from "react";

/** The phone has no rail, so the button floats over the list. */
export const CreateButton: FC = () => {
  const { openDialog } = useLibrary();
  return (
    <button
      type="button"
      className="fixed right-4 bottom-[calc(74px_+_env(safe-area-inset-bottom))] z-10 flex h-14 items-center gap-2.5 rounded-2xl bg-accent px-5 text-[15px] font-semibold text-on-accent shadow-lg md:hidden"
      onClick={() => openDialog({ type: "create", kind: "document" })}
    >
      <LineIcon name="plus" className="size-5" />
      Create
    </button>
  );
};
