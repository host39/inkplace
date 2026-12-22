import type { UserResponse } from "@rsauth/contracts";
import { createContext, use } from "react";

export type Session = {
  user: UserResponse;
  /** Shows a new name at once. */
  setUser: (user: UserResponse) => void;
  signOut: () => Promise<void>;
};

export const SessionContext = createContext<Session | undefined>(undefined);

export function useSession(): Session {
  const session = use(SessionContext);
  if (!session) {
    throw new Error("web.session.missing");
  }
  return session;
}
