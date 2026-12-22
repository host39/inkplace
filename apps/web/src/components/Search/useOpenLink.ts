import { resolveLink } from "@web/api/routes/documents";
import { useAction } from "@web/hooks/useAction";
import { editorPath, folderPath } from "@web/routes/path";
import { useNavigate } from "react-router-dom";

export type OpenLink = {
  isRunning: boolean;
  error?: string;
  /** Opens a link somebody copied from Nextcloud or OxiCloud, and answers whether it worked. */
  open: (url: string) => Promise<boolean>;
};

export function useOpenLink(): OpenLink {
  const navigate = useNavigate();
  const { isRunning, error, run } = useAction();
  const open = (url: string) =>
    run(async () => {
      const entry = await resolveLink(url);
      navigate(entry.isFolder ? folderPath(entry) : editorPath(entry));
    });
  return { isRunning, error, open };
}
