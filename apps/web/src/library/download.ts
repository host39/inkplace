import type { PlaceDto } from "@inkspace/contracts";
import { fetchContent } from "@web/api/routes/documents";
import { fileName } from "@web/library/files";

/** Saves a file on the device. The request needs the session, so a plain link will not do. */
export async function downloadFile(place: PlaceDto): Promise<void> {
  const url = URL.createObjectURL(await fetchContent(place));
  const link = document.createElement("a");
  link.href = url;
  link.download = fileName(place.path);
  link.click();
  // The browser reads the address after the click returns.
  setTimeout(() => URL.revokeObjectURL(url), 60_000);
}
