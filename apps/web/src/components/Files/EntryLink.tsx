import type { EntryDto } from "@inkspace/contracts";
import { splitName } from "@web/library/files";
import { usePreferences } from "@web/preferences";
import { editorPath, folderPath } from "@web/routes/path";
import type { FC } from "react";
import { Link } from "react-router-dom";

type EntryLinkProps = {
  entry: EntryDto;
  className?: string;
  onOpen?: () => void;
};

/** The name of a file or folder, which opens it. */
export const EntryLink: FC<EntryLinkProps> = ({ entry, className = "", onOpen }) => {
  const { openIn } = usePreferences();
  const { stem, extension } = splitName(entry.name);
  const opensTab = !entry.isFolder && openIn === "new-tab";
  return (
    <Link
      to={entry.isFolder ? folderPath(entry) : editorPath(entry)}
      target={opensTab ? "_blank" : undefined}
      title={entry.name}
      data-entry={`${entry.sourceId}/${entry.path}`}
      className={`truncate font-medium hover:underline ${className}`}
      onClick={onOpen}
    >
      {entry.isFolder ? entry.name : stem}
      {!entry.isFolder && extension && <span className="font-normal text-muted">.{extension}</span>}
    </Link>
  );
};
