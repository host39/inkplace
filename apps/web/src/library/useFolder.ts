import type { PlaceDto } from "@inkspace/contracts";
import { useLibrary } from "@web/library/context";
import { canSaveIn } from "@web/library/files";
import path, { readHash } from "@web/routes/path";
import { matchPath, useLocation } from "react-router-dom";

/** The folder that is on screen, if it is one. */
export function useOpenFolder(): PlaceDto | undefined {
  const { pathname, hash } = useLocation();
  const sourceId = matchPath(path.source, pathname)?.params.sourceId;
  return sourceId ? { sourceId, path: readHash(hash).get("path") ?? "" } : undefined;
}

/** Where a new file goes at first: the folder on screen, or the person's own files. */
export function useDefaultFolder(): PlaceDto {
  const { sources, findSource } = useLibrary();
  const folder = useOpenFolder();
  if (folder && canSaveIn(findSource(folder.sourceId), folder.path)) {
    return folder;
  }
  const own = sources.find((source) => source.kind === "my_files");
  return { sourceId: own?.id ?? "", path: "" };
}
