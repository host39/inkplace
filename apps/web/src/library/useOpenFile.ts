import type { PlaceDto } from "@inkspace/contracts";
import { usePreferences } from "@web/preferences";
import { editorPath } from "@web/routes/path";
import { useNavigate } from "react-router-dom";

/** Opens a document the way the person chose in the settings. */
export function useOpenFile(): (place: PlaceDto) => void {
  const { openIn } = usePreferences();
  const navigate = useNavigate();
  return (place) => {
    if (openIn === "new-tab") {
      window.open(editorPath(place), "_blank", "noopener");
    } else {
      navigate(editorPath(place));
    }
  };
}
