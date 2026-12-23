import { invoke } from "@tauri-apps/api/core";

// The commands of the app (`src/commands.rs`).

export type Certificate = {
  /** With the port when it is not the usual one. */
  host: string;
  issuedBy: string;
  /** Seconds since 1970. */
  validUntil: number;
  fingerprint: string;
  isOutOfDate: boolean;
};

export type RefusedCertificate = Certificate & {
  /** The server itself, and not something that its web app uses. */
  isServer: boolean;
  /** The person trusted another certificate of this host before. */
  isChanged: boolean;
};

export type ConnectPage = {
  server: string | null;
  /** Goes to the server without a question. */
  connects: boolean;
  problem: string | null;
  refused: RefusedCertificate | null;
  trusted: Certificate[];
};

export const readPage = () => invoke<ConnectPage>("connect_page");

/** Resolves with the address to go to. */
export const connect = (address: string) => invoke<string>("connect", { address });

export const trust = () => invoke<string | null>("trust");

export const decline = () => invoke<string | null>("decline");

export const forget = (host: string) => invoke<void>("forget", { host });
