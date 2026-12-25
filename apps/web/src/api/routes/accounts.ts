import {
  authRoutes,
  bindToServer,
  opaqueLoginStartBodySchema,
  opaquePasswordStartBodySchema,
  opaqueRegisterStartBodySchema,
  type SetupStatusResponse,
  type SignInResponse,
  setupStatusBodySchema,
  signInBodySchema,
  type UserResponse,
  userBodySchema,
  userListBodySchema,
} from "@rsauth/contracts";
import { ApiError, apiFetch, apiSend } from "@web/api/client";
import API from "@web/api/endpoints";
import { API_URL } from "@web/config";
import { readDevice, storeDevice } from "@web/session/device";

export type Registration = {
  username: string;
  displayName: string;
  password: string;
  /** Only for the first account. */
  setupToken?: string;
};

/** A session, and what the password opens in the encryption of the account. */
export type SignedIn = {
  token: string;
  password: PasswordKeys;
};

export type PasswordKeys = {
  /** What opened the encryption until now. */
  opens: string;
  /** What has to open it from now on. The same, unless the password was registered again. */
  stays: string;
};

const PEOPLE_PER_PAGE = 100;

/** The password protocol comes with its own WebAssembly, so it loads when somebody needs it. */
async function loadOpaque() {
  const opaque = await import("@serenity-kit/opaque");
  await opaque.ready;
  return opaque.client;
}

function post(body?: unknown) {
  return { method: "POST", body } as const;
}

function wrongPassword(message: string): ApiError {
  return new ApiError(message, 401, "INVALID_CREDENTIALS");
}

/** Makes a sign-in for the server that gets it, so that it is worth nothing at another one. */
function proveServer(sessionKey: string): Promise<string> {
  return bindToServer(new URL(API_URL, location.href).href, sessionKey);
}

export async function fetchSetupStatus(): Promise<SetupStatusResponse> {
  return (await apiFetch(API.accounts(authRoutes.setup), setupStatusBodySchema)).data;
}

export async function fetchMe(): Promise<UserResponse> {
  return (await apiFetch(API.accounts(authRoutes.me), userBodySchema)).data;
}

/** Signs in over OPAQUE. The password never leaves the browser. */
export async function signIn(username: string, password: string): Promise<SignedIn> {
  const client = await loadOpaque();
  const { clientLoginState, startLoginRequest } = client.startLogin({ password });
  const { data: step } = await apiFetch(
    API.accounts(authRoutes.opaqueLoginStart),
    opaqueLoginStartBodySchema,
    post({
      username,
      credentialRequest: startLoginRequest,
      device: readDevice(username),
    })
  );
  const login = client.finishLogin({
    clientLoginState,
    loginResponse: step.credentialResponse,
    password,
  });
  if (!login) {
    throw wrongPassword("Wrong username or password.");
  }
  const { data } = await apiFetch(
    API.accounts(authRoutes.opaqueLoginFinish),
    signInBodySchema,
    post({
      login: step.login,
      credentialFinalization: login.finishLoginRequest,
      serverProof: await proveServer(login.sessionKey),
    })
  );
  if (data.device) {
    storeDevice(username, data.device);
  }
  const opens = login.exportKey;
  const stays = data.rekey ? await rekey(data.rekey, data.token, password) : opens;
  return { token: data.token, password: { opens, stays } };
}

/** Registers the same password again after the operator changed `AUTH_OPAQUE_SETUP`. */
async function rekey(grant: string, token: string, password: string): Promise<string> {
  const client = await loadOpaque();
  const { clientRegistrationState, registrationRequest } = client.startRegistration({ password });
  const { data: step } = await apiFetch(
    API.accounts(authRoutes.opaqueRekeyStart),
    opaqueRegisterStartBodySchema,
    { ...post({ rekey: grant, registrationRequest }), token }
  );
  const { registrationRecord, exportKey } = client.finishRegistration({
    clientRegistrationState,
    registrationResponse: step.registrationResponse,
    password,
  });
  await apiSend(API.accounts(authRoutes.opaqueRekeyFinish), {
    ...post({ registration: step.registration, registrationRecord }),
    token,
  });
  return exportKey;
}

export async function register(registration: Registration): Promise<SignInResponse> {
  const { username, displayName, password, setupToken } = registration;
  const client = await loadOpaque();
  const { clientRegistrationState, registrationRequest } = client.startRegistration({ password });
  const { data: step } = await apiFetch(
    API.accounts(authRoutes.opaqueRegisterStart),
    opaqueRegisterStartBodySchema,
    post({ username, registrationRequest })
  );
  const { registrationRecord } = client.finishRegistration({
    clientRegistrationState,
    registrationResponse: step.registrationResponse,
    password,
  });
  const { data } = await apiFetch(
    API.accounts(authRoutes.opaqueRegisterFinish),
    signInBodySchema,
    post({ registration: step.registration, displayName, setupToken, registrationRecord })
  );
  return data;
}

/** Signs out every other device of the person. */
export async function changePassword(
  username: string,
  current: string,
  next: string
): Promise<PasswordKeys> {
  const client = await loadOpaque();
  const { clientLoginState, startLoginRequest } = client.startLogin({ password: current });
  const { clientRegistrationState, registrationRequest } = client.startRegistration({
    password: next,
  });
  const { data: step } = await apiFetch(
    API.accounts(authRoutes.opaquePasswordStart),
    opaquePasswordStartBodySchema,
    post({
      credentialRequest: startLoginRequest,
      registrationRequest,
      device: readDevice(username),
    })
  );
  const login = client.finishLogin({
    clientLoginState,
    loginResponse: step.credentialResponse,
    password: current,
  });
  if (!login) {
    throw wrongPassword("The current password is wrong.");
  }
  const { registrationRecord, exportKey } = client.finishRegistration({
    clientRegistrationState,
    registrationResponse: step.registrationResponse,
    password: next,
  });
  await apiSend(
    API.accounts(authRoutes.opaquePasswordFinish),
    post({
      change: step.change,
      credentialFinalization: login.finishLoginRequest,
      serverProof: await proveServer(login.sessionKey),
      registrationRecord,
    })
  );
  return { opens: login.exportKey, stays: exportKey };
}

export async function renameMe(displayName: string): Promise<UserResponse> {
  const options = { method: "PATCH", body: { displayName } } as const;
  return (await apiFetch(API.accounts(authRoutes.me), userBodySchema, options)).data;
}

/** Ends the session of this browser, or the one of `token`. */
export function signOut(token?: string): Promise<void> {
  return apiSend(API.accounts(authRoutes.logout), { ...post(), token });
}

/** Everyone with an account, by username. For administrators. */
export async function fetchPeople(signal?: AbortSignal): Promise<UserResponse[]> {
  const people: UserResponse[] = [];
  for (;;) {
    const query = new URLSearchParams({
      offset: String(people.length),
      limit: String(PEOPLE_PER_PAGE),
    });
    const path = `${API.accounts(authRoutes.users)}?${query}`;
    const { items, total } = await apiFetch(path, userListBodySchema, { signal });
    people.push(...items);
    if (items.length === 0 || people.length >= total) {
      return people;
    }
  }
}

export function approvePerson(id: string): Promise<void> {
  return apiSend(API.accounts(authRoutes.approveUser(id)), post());
}

/** Deletes an account that waits for approval. */
export function rejectPerson(id: string): Promise<void> {
  return apiSend(API.accounts(authRoutes.rejectUser(id)), post());
}

export function setPersonDisabled(id: string, disabled: boolean): Promise<void> {
  return apiSend(API.accounts(authRoutes.user(id)), { method: "PATCH", body: { disabled } });
}
