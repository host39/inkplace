import type { PlaceDto } from "@inkspace/contracts";
import { isApp } from "@web/device/app";
import { usePreferences } from "@web/preferences";
import { editorPath } from "@web/routes/path";
import { useNavigate } from "react-router-dom";

/** Whether documents open in a new tab. The apps have one window. */
export function useOpensTab(): boolean {
  return usePreferences().openIn === "new-tab" && !isApp;
}

/** Opens a document the way the person chose in the settings. */
export function useOpenFile(): (place: PlaceDto) => void {
  const opensTab = useOpensTab();
  const navigate = useNavigate();
  return (place) => {
    if (opensTab) {
      window.open(editorPath(place), "_blank", "noopener");
    } else {
      navigate(editorPath(place));
    }
  };
}
