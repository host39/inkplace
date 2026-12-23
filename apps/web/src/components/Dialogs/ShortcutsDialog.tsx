import { Key } from "@web/components/Icon/Key";
import { Modal } from "@web/components/Modal/Modal";
import { useLibrary } from "@web/library/context";
import type { FC } from "react";

type Shortcut = [label: string, keys: string[]];

const GROUPS: { title: string; shortcuts: Shortcut[] }[] = [
  {
    title: "Anywhere",
    shortcuts: [
      ["Show Shortcuts", ["Shift", "?"]],
      ["Search", ["/"]],
      ["Create", ["C"]],
      ["Go Home", ["G", "then", "H"]],
      ["Go to Sources", ["G", "then", "S"]],
    ],
  },
  {
    title: "File Lists",
    shortcuts: [
      ["Move Between Files", ["↑", "↓"]],
      ["Open File", ["Enter"]],
      ["Show Details", ["I"]],
      ["Switch List and Grid", ["V"]],
    ],
  },
  {
    title: "Editors",
    shortcuts: [
      ["Save Now", ["Ctrl", "S"]],
      ["Print", ["Ctrl", "P"]],
    ],
  },
];

export const ShortcutsDialog: FC = () => {
  const { openDialog } = useLibrary();
  return (
    <Modal title="Keyboard Shortcuts" size="wide" onClose={() => openDialog(undefined)}>
      <div className="grid gap-x-6 gap-y-5 sm:grid-cols-3">
        {GROUPS.map(({ title, shortcuts }) => (
          <section key={title}>
            <h3 className="border-b border-line pb-2 text-xs font-semibold text-muted">{title}</h3>
            <dl className="text-[13px]">
              {shortcuts.map(([label, keys]) => (
                <div key={label} className="flex justify-between gap-3 border-b border-line py-2">
                  <dt>{label}</dt>
                  <dd className="flex gap-1">
                    {keys.map((key) => (
                      <Key key={key}>{key}</Key>
                    ))}
                  </dd>
                </div>
              ))}
            </dl>
          </section>
        ))}
      </div>
    </Modal>
  );
};
