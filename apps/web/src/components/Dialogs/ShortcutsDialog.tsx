import { Modal } from "@web/components/Modal/Modal";
import { useLibrary } from "@web/library/context";
import type { FC } from "react";

const SHORTCUTS: [string, string[]][] = [
  ["Search", ["/"]],
  ["Create", ["C"]],
  ["Go to Home", ["G", "H"]],
  ["Go to Sources", ["G", "S"]],
  ["Move Between Files", ["↑", "↓"]],
  ["Open", ["Enter"]],
  ["Details", ["I"]],
  ["Switch List and Grid", ["V"]],
  ["Help", ["?"]],
];

export const ShortcutsDialog: FC = () => {
  const { openDialog } = useLibrary();
  return (
    <Modal title="Keyboard Shortcuts" onClose={() => openDialog(undefined)}>
      <dl className="text-[13px]">
        {SHORTCUTS.map(([label, keys]) => (
          <div key={label} className="flex justify-between border-b border-line py-2">
            <dt>{label}</dt>
            <dd className="flex gap-1">
              {keys.map((key) => (
                <kbd
                  key={key}
                  className="min-w-6 rounded border border-line bg-canvas px-1.5 text-center font-sans text-xs leading-5"
                >
                  {key}
                </kbd>
              ))}
            </dd>
          </div>
        ))}
      </dl>
    </Modal>
  );
};
