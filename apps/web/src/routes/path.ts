import type { DocumentKindDto, PlaceDto } from "@inkspace/contracts";

const path = {
  home: "/",
  documents: "/documents",
  spreadsheets: "/spreadsheets",
  presentations: "/presentations",
  search: "/search",
  sources: "/sources",
  source: "/sources/:sourceId",
  editor: "/edit",
  /** OAuth2 servers send people back here. The API builds the address from `APP_URL`. */
  connected: "/connections/callback",
  settings: "/settings",
  account: "/settings/account",
  people: "/settings/people",
  notFound: "*",
};

export const KIND_PATHS: Record<DocumentKindDto, string> = {
  document: path.documents,
  spreadsheet: path.spreadsheets,
  presentation: path.presentations,
};

export function folderPath(place: PlaceDto): string {
  const folder = place.path ? `?${new URLSearchParams({ path: place.path })}` : "";
  return `${path.sources}/${encodeURIComponent(place.sourceId)}${folder}`;
}

export function editorPath({ sourceId, path: file }: PlaceDto): string {
  return `${path.editor}?${new URLSearchParams({ source: sourceId, path: file })}`;
}

export default path;
