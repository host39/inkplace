import { errorResponseSchema, REQUEST_ID_HEADER } from "@inkspace/contracts";
import { API_URL } from "@web/config";
import { log } from "@web/logging";
import { clearToken, readToken } from "@web/session/token";

type ResponseSchema<T> = {
  parse: (body: unknown) => T;
};

type RequestOptions = {
  method?: "GET" | "POST" | "PUT" | "PATCH" | "DELETE";
  /** Sent as JSON, or as it is when it is a `Blob`. */
  body?: unknown;
  signal?: AbortSignal;
  /** A status that is an answer here and no failure worth a line in the log. */
  expects?: number;
  /** Another session than the one of this browser. */
  token?: string | null;
};

export class ApiError extends Error {
  constructor(
    message: string,
    readonly status: number,
    readonly code?: string,
    readonly requestId?: string
  ) {
    super(message);
    this.name = "ApiError";
  }
}

/** A failure of this browser, in words for people. */
export function refusal(message: string, code: string): ApiError {
  return new ApiError(message, 0, code);
}

/** What to show a person about a failure. */
export function describeError(error: unknown): string {
  if (error instanceof ApiError) {
    return error.message;
  }
  // `fetch` throws a TypeError when there is no answer at all.
  return error instanceof TypeError
    ? "The Inkspace server does not answer."
    : "Something went wrong. Try again.";
}

export function hasCode(error: unknown, code: string): boolean {
  return error instanceof ApiError && error.code === code;
}

/** What a proxy means when the server behind it is down or still starting. */
const NO_ANSWER = [502, 503, 504];

const withoutAnswer = (status: number) =>
  NO_ANSWER.includes(status)
    ? "The server is not answering. Try again in a moment."
    : `Request failed with status ${status}`;

async function readError(response: Response): Promise<ApiError> {
  const requestId = response.headers.get(REQUEST_ID_HEADER) ?? undefined;
  const parsed = errorResponseSchema.safeParse(await response.json().catch(() => undefined));
  const message = parsed.success ? parsed.data.error : withoutAnswer(response.status);
  return new ApiError(message, response.status, parsed.data?.code, requestId);
}

async function send(
  path: string,
  { method = "GET", body, signal, expects, token = readToken() }: RequestOptions
) {
  const headers = new Headers();
  if (token) {
    headers.set("Authorization", `Bearer ${token}`);
  }
  const isFile = body instanceof Blob;
  if (body !== undefined) {
    headers.set("Content-Type", isFile ? "application/octet-stream" : "application/json");
  }
  const response = await fetch(`${API_URL}${path}`, {
    method,
    headers,
    body: isFile || body === undefined ? body : JSON.stringify(body),
    signal,
  });

  if (!response.ok) {
    const error = await readError(response);
    if (error.status !== expects) {
      log("warn", "web.api.request.failed", {
        // The query holds names of files.
        path: path.split("?", 1)[0],
        status: error.status,
        code: error.code,
        requestId: error.requestId,
      });
    }
    // Another sign-in may have replaced the token while this request was on its way.
    if (error.status === 401 && error.code === "UNAUTHORIZED" && token === readToken()) {
      clearToken();
    }
    throw error;
  }
  return response;
}

export async function apiFetch<T>(
  path: string,
  schema: ResponseSchema<T>,
  options: RequestOptions = {}
): Promise<T> {
  const response = await send(path, options);
  return schema.parse(await response.json());
}

/** A request whose answer has no body. */
export async function apiSend(path: string, options: RequestOptions): Promise<void> {
  await send(path, options);
}

export async function apiBlob(path: string): Promise<Blob> {
  const response = await send(path, {});
  return response.blob();
}

export function codeOf(error: unknown): string | undefined {
  return error instanceof ApiError ? error.code : undefined;
}
