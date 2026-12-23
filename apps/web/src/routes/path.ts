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
  documentEditor: "/settings/editor",
  certificates: "/settings/certificates",
  account: "/settings/account",
  encryption: "/settings/encryption",
  people: "/settings/people",
  notFound: "*",
};

export const KIND_PATHS: Record<DocumentKindDto, string> = {
  document: path.documents,
  spreadsheet: path.spreadsheets,
  presentation: path.presentations,
};

// Names of files go behind the `#`, because browsers never send that part to a server.

export function folderPath(place: PlaceDto): string {
  const folder = place.path ? `#${new URLSearchParams({ path: place.path })}` : "";
  return `${path.sources}/${encodeURIComponent(place.sourceId)}${folder}`;
}

export function editorPath({ sourceId, path: file }: PlaceDto): string {
  return `${path.editor}#${new URLSearchParams({ source: sourceId, path: file })}`;
}

export function searchPath(query: string): string {
  return query ? `${path.search}#${new URLSearchParams({ query })}` : path.search;
}

/** What one of these addresses says behind the `#`. */
export function readHash(hash: string): URLSearchParams {
  return new URLSearchParams(hash.slice(1));
}

export default path;
