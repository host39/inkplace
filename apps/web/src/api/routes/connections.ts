import {
  type CloudServerDto,
  type ConnectionDto,
  type ConnectRequest,
  cloudServerSchema,
  connectionSchema,
  detailsResponseSchema,
  type FinishSignInRequest,
  listResponseSchema,
  type SignInResult,
  type StartedSignInDto,
  type StartSignInRequest,
  signInResultSchema,
  startedSignInSchema,
} from "@inkspace/contracts";
import { apiFetch, apiSend } from "@web/api/client";
import API from "@web/api/endpoints";

const serversResponse = listResponseSchema(cloudServerSchema);
const connectionsResponse = listResponseSchema(connectionSchema);
const connectionResponse = detailsResponseSchema(connectionSchema);
const startedResponse = detailsResponseSchema(startedSignInSchema);
const resultResponse = detailsResponseSchema(signInResultSchema);

export async function fetchServers(signal?: AbortSignal): Promise<CloudServerDto[]> {
  return (await apiFetch(API.servers, serversResponse, { signal })).items;
}

export async function fetchConnections(signal?: AbortSignal): Promise<ConnectionDto[]> {
  return (await apiFetch(API.connections, connectionsResponse, { signal })).items;
}

export async function connectAccount(body: ConnectRequest): Promise<ConnectionDto> {
  return (await apiFetch(API.connections, connectionResponse, { method: "POST", body })).data;
}

export function disconnectAccount(id: string): Promise<void> {
  return apiSend(API.connection(id), { method: "DELETE" });
}

export async function startSignIn(body: StartSignInRequest): Promise<StartedSignInDto> {
  return (await apiFetch(API.startSignIn, startedResponse, { method: "POST", body })).data;
}

export async function pollSignIn(ticket: string, signal: AbortSignal): Promise<SignInResult> {
  const options = { method: "POST", body: { ticket }, signal } as const;
  return (await apiFetch(API.pollSignIn, resultResponse, options)).data;
}

export async function finishSignIn(body: FinishSignInRequest): Promise<ConnectionDto> {
  return (await apiFetch(API.finishSignIn, connectionResponse, { method: "POST", body })).data;
}
