import type { EntryDto } from "@inkspace/contracts";
import { entryKey, splitName } from "@web/library/files";
import { usePreferences } from "@web/preferences";
import { editorPath, folderPath } from "@web/routes/path";
import type { FC } from "react";
import { Link } from "react-router-dom";

type EntryLinkProps = {
  entry: EntryDto;
  className?: string;
  onOpen?: () => void;
};

/** The name of a file or folder, which opens it. The icon next to it shows the type. */
export const EntryLink: FC<EntryLinkProps> = ({ entry, className = "", onOpen }) => {
  const { openIn } = usePreferences();
  const label = entry.isFolder ? entry.name : splitName(entry.name).stem;
  const opensTab = !entry.isFolder && openIn === "new-tab";
  if (!entry.isReachable) {
    return (
      <span title={entry.name} className={`truncate font-medium text-muted ${className}`}>
        {label}
      </span>
    );
  }
  return (
    <Link
      to={entry.isFolder ? folderPath(entry) : editorPath(entry)}
      target={opensTab ? "_blank" : undefined}
      title={entry.name}
      data-entry={entryKey(entry)}
      className={`truncate font-medium hover:underline ${className}`}
      onClick={onOpen}
    >
      {label}
    </Link>
  );
};
