import { newPasswordSchema } from "@rsauth/contracts";

/** Why two typed passwords will not do. The server never sees them, so only the browser can tell. */
export function passwordProblem(password: string, repeated: string): string | undefined {
  const parsed = newPasswordSchema.safeParse(password);
  if (!parsed.success) {
    return parsed.error.issues[0]?.message;
  }
  return password === repeated ? undefined : "The passwords do not match.";
}
