import type {
  AssistantDto,
  DocumentKindDto,
  EntryDto,
  PlaceDto,
  SourceCheckDto,
  SourceDto,
  SourceStatusDto,
} from "@inkspace/contracts";
import { createContext, use } from "react";

/** A dialog that any page can open. */
export type Dialog =
  | { type: "create"; kind: DocumentKindDto }
  | { type: "upload" }
  | { type: "copy"; place: PlaceDto; isElsewhere: boolean }
  | { type: "delete"; entry: EntryDto }
  | { type: "unlock" }
  | { type: "connect" }
  | { type: "disconnect"; source: SourceDto }
  | { type: "shortcuts" };

/** Why a source gives no files. */
export type Trouble = { error: string; code?: string };

export type Library = {
  sources: SourceDto[];
  findSource: (id: string) => SourceDto | undefined;
  /** Sources that did not answer the last time, by id. */
  troubles: ReadonlyMap<string, Trouble>;
  /** What the last check of every source found, by id. Empty until the first one is there. */
  checks: ReadonlyMap<string, SourceCheckDto>;
  /** Asks every source right now. */
  checkAll: () => Promise<void>;
  /** Hidden from the app unless the operator set up a model. */
  assistant?: AssistantDto;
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
