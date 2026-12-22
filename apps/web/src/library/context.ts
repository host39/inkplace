import type {
  DocumentKindDto,
  EntryDto,
  PlaceDto,
  SourceDto,
  SourceStatusDto,
} from "@inkspace/contracts";
import { createContext, use } from "react";

/** A dialog that any page can open. */
export type Dialog =
  | { type: "create"; kind: DocumentKindDto }
  | { type: "upload" }
  | { type: "copy"; place: PlaceDto }
  | { type: "delete"; entry: EntryDto }
  | { type: "unlock" }
  | { type: "connect" }
  | { type: "disconnect"; source: SourceDto }
  | { type: "shortcuts" };

export type Library = {
  sources: SourceDto[];
  findSource: (id: string) => SourceDto | undefined;
  /** Sources that did not answer the last time, by id. */
  troubles: ReadonlyMap<string, SourceStatusDto>;
  /** Takes over what an answer told about its sources. */
  reportStatuses: (statuses: SourceStatusDto[]) => void;
  /** Grows when files or sources may have changed, so lists load again. */
  revision: number;
  refresh: () => void;
  dialog?: Dialog;
  openDialog: (dialog: Dialog | undefined) => void;
  /** The file whose details are open. */
  details?: EntryDto;
  showDetails: (entry: EntryDto | undefined) => void;
};

export const LibraryContext = createContext<Library | undefined>(undefined);

export function useLibrary(): Library {
  const library = use(LibraryContext);
  if (!library) {
    throw new Error("web.library.missing");
  }
  return library;
}
