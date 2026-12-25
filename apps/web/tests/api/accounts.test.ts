// Signing in over OPAQUE, against the server side of the same library.

import { bindToServer } from "@rsauth/contracts";
import { afterEach, beforeEach, expect, rstest, test } from "@rstest/core";
import { ready, server } from "@serenity-kit/opaque";
import { changePassword, register, signIn } from "@web/api/routes/accounts";
import { API_URL } from "@web/config";
import { clearToken } from "@web/session/token";

type Sent = Record<string, string | undefined>;

const PASSWORD = "correct horse battery";

let setup: string;
let record: string;
/** What the last start of each kind carried. */
let devices: Record<string, string | undefined>;
/** What the server keeps between the start and the finish of a sign-in. */
let state: string;

function startLogin(request: Sent): string {
  const { serverLoginState, loginResponse } = server.startLogin({
    serverSetup: setup,
    userIdentifier: "jane",
    registrationRecord: record,
    startLoginRequest: request.credentialRequest ?? "",
  });
  state = serverLoginState;
  return loginResponse;
}

async function checkProof(request: Sent): Promise<void> {
  const { sessionKey } = server.finishLogin({
    serverLoginState: state,
    finishLoginRequest: request.credentialFinalization ?? "",
  });
  expect(request.serverProof).toBe(await bindToServer(API_URL, sessionKey));
}

function startRegistration({ registrationRequest = "" }: Sent): string {
  const about = { serverSetup: setup, userIdentifier: "jane", registrationRequest };
  return server.createRegistrationResponse(about).registrationResponse;
}

async function serve(route: string, request: Sent): Promise<unknown> {
  const user = {
    id: "00000000-0000-4000-8000-000000000001",
    username: "Jane",
    displayName: "Jane",
    role: "user",
    disabled: false,
    pending: false,
    methods: ["password"],
    createdAt: "2026-12-25T00:00:00Z",
    updatedAt: "2026-12-25T00:00:00Z",
  };
  const expiresAt = "2026-12-26T00:00:00Z";
  const session = { token: "session", expiresAt, user };
  switch (route) {
    case "register/start":
      return {
        registration: "r",
        expiresAt,
        registrationResponse: startRegistration(request),
      };
    case "register/finish":
      record = request.registrationRecord ?? "";
      return session;
    case "login/start":
      devices.login = request.device;
      return { login: "l", expiresAt, credentialResponse: startLogin(request) };
    case "login/finish":
      await checkProof(request);
      return devices.login ? session : { ...session, device: "this-browser" };
    case "password/start":
      devices.password = request.device;
      return {
        change: "c",
        expiresAt,
        credentialResponse: startLogin(request),
        registrationResponse: startRegistration(request),
      };
    case "password/finish":
      await checkProof(request);
      record = request.registrationRecord ?? "";
      return { passkeysEnded: 0 };
    default:
      throw new Error(route);
  }
}

beforeEach(async () => {
  await ready;
  setup = server.createSetup();
  devices = {};
  const stored = new Map<string, string>();
  rstest.stubGlobal("localStorage", {
    getItem: (name: string) => stored.get(name) ?? null,
    setItem: (name: string, value: string) => stored.set(name, value),
    removeItem: (name: string) => stored.delete(name),
  });
  rstest.stubGlobal("window", new EventTarget());
  rstest.stubGlobal("location", { href: "https://ink.example/settings" });
  rstest.stubGlobal("fetch", async (url: string, { body }: RequestInit) => {
    const [, route = ""] = url.split("/auth/opaque/");
    return Response.json({ data: await serve(route, JSON.parse(String(body))) });
  });
  await register({ username: "Jane", displayName: "Jane", password: PASSWORD });
});

afterEach(() => {
  rstest.unstubAllGlobals();
});

test("a sign-in is made for the server that gets it, and the browser stays known", async () => {
  await signIn("Jane", PASSWORD);
  expect(devices.login).toBeUndefined();
  clearToken();
  await signIn("jane", PASSWORD);
  expect(devices.login).toBe("this-browser");

  await changePassword("Jane", PASSWORD, "another long password");
  expect(devices.password).toBe("this-browser");
  await signIn("Jane", "another long password");
  await expect(signIn("Jane", PASSWORD)).rejects.toMatchObject({ code: "INVALID_CREDENTIALS" });
});
