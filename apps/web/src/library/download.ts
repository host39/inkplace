import type { PlaceDto } from "@inkspace/contracts";
import { isApp, saveInApp } from "@web/device/app";
import { fetchContent } from "@web/library/documents";
import { fileName } from "@web/library/files";

/** Saves a file on the device. The request needs the session, so a plain link will not do. */
export async function downloadFile(place: PlaceDto): Promise<void> {
  await saveOnDevice(await fetchContent(place), fileName(place.path));
}

export async function saveOnDevice(content: Blob, name: string): Promise<void> {
  if (isApp) {
    return saveInApp(content, name);
  }
  const url = URL.createObjectURL(content);
  const link = document.createElement("a");
  link.href = url;
  link.download = name;
  link.click();
  // The browser reads the address after the click returns.
  setTimeout(() => URL.revokeObjectURL(url), 60_000);
}
