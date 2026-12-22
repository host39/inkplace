import { expect, test } from "@rstest/core";
import { editorPath, folderPath, readHash, searchPath } from "@web/routes/path";

test("addresses keep names out of the part that servers see", () => {
  const place = { sourceId: "my-files", path: "Zoë & Co/100% #1.docx" };
  for (const address of [editorPath(place), folderPath(place), searchPath(place.path)]) {
    const url = new URL(address, "https://ink.example");
    expect(url.pathname + url.search).not.toMatch(/docx|Co/);
    expect([...readHash(url.hash).values()]).toContain(place.path);
  }
});
