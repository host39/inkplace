import { refusal } from "@web/api/client";
import document from "@web/assets/blank/document.docx";
import presentation from "@web/assets/blank/presentation.pptx";
import spreadsheet from "@web/assets/blank/spreadsheet.xlsx";
import { splitName } from "@web/library/files";

const BLANK: Record<string, string> = { docx: document, pptx: presentation, xlsx: spreadsheet };

/** A new document. The document server makes those of other sources, and it cannot read this one. */
export async function blankDocument(path: string): Promise<Blob> {
  const url = BLANK[splitName(path).extension.toLowerCase()];
  if (!url) {
    return new Blob();
  }
  const response = await fetch(url);
  if (!response.ok) {
    throw refusal("A blank document did not load. Reload the page.", "BLANK_MISSING");
  }
  return response.blob();
}
