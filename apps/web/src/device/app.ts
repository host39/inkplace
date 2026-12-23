import { invoke, isTauri } from "@tauri-apps/api/core";

// The apps for Linux and Android show this web app in a window of their own and offer it a few
// commands (`packages/native/src/commands.rs`). A browser has none of them.

/** Whether this page runs in one of the apps, which have a single window and no tabs. */
export const isApp = isTauri();

/** Leaves for the page of the app where people choose a server. */
export const changeServer = () => invoke<void>("change_server");

function toBase64(content: Blob): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    // `data:<type>;base64,<content>`
    reader.onload = () => resolve(String(reader.result).split(",", 2)[1] ?? "");
    reader.onerror = () => reject(reader.error);
    reader.readAsDataURL(content);
  });
}

/** Asks where to save a file. Web views leave out the downloads that a page makes itself. */
export async function saveInApp(content: Blob, name: string): Promise<void> {
  await invoke<boolean>("save_file", { name, content: await toBase64(content) });
}
