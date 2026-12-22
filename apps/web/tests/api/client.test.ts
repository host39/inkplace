import { afterEach, beforeEach, expect, rstest, test } from "@rstest/core";
import { ApiError, apiSend, describeError, hasCode } from "@web/api/client";
import { readToken, storeToken } from "@web/session/token";

const fetchMock = rstest.fn<typeof fetch>();

function refuse(status: number, code: string) {
  const body = JSON.stringify({ error: "No.", code });
  return new Response(body, { status, headers: { "X-Request-Id": "request-1" } });
}

beforeEach(() => {
  const items = new Map<string, string>();
  rstest.stubGlobal("localStorage", {
    getItem: (key: string) => items.get(key) ?? null,
    setItem: (key: string, value: string) => items.set(key, value),
    removeItem: (key: string) => items.delete(key),
  });
  rstest.stubGlobal("window", new EventTarget());
  rstest.stubGlobal("fetch", fetchMock);
  rstest.spyOn(console, "warn").mockImplementation(() => undefined);
  storeToken("first", "jane");
});

afterEach(() => {
  fetchMock.mockReset();
  rstest.unstubAllGlobals();
});

test("sends the session and JSON", async () => {
  fetchMock.mockResolvedValue(new Response(null, { status: 204 }));
  await apiSend("/api/things", { method: "POST", body: { name: "Plan" } });
  const [url, request] = fetchMock.mock.calls[0] ?? [];
  const headers = request?.headers as Headers;
  expect(String(url)).toMatch(/\/api\/things$/);
  expect(headers.get("Authorization")).toBe("Bearer first");
  expect(headers.get("Content-Type")).toBe("application/json");
  expect(request?.body).toBe('{"name":"Plan"}');
});

test("keeps the code and the message of a refusal", async () => {
  fetchMock.mockResolvedValue(refuse(422, "ENTRY_EXISTS"));
  const error = await apiSend("/api/things", { method: "PUT" }).catch((reason) => reason);
  expect(error).toBeInstanceOf(ApiError);
  expect(hasCode(error, "ENTRY_EXISTS")).toBe(true);
  expect(describeError(error)).toBe("No.");
  expect(error.requestId).toBe("request-1");
  expect(readToken()).toBe("first");
});

test("signs out when the session ended", async () => {
  fetchMock.mockResolvedValue(refuse(401, "UNAUTHORIZED"));
  await expect(apiSend("/api/things", {})).rejects.toThrow();
  expect(readToken()).toBeNull();
});

test("a wrong password does not end the session", async () => {
  fetchMock.mockResolvedValue(refuse(401, "INVALID_CREDENTIALS"));
  await expect(apiSend("/api/things", {})).rejects.toThrow();
  expect(readToken()).toBe("first");
});

test("a late refusal does not end the next session", async () => {
  fetchMock.mockImplementation(async () => {
    storeToken("second", "jane");
    return refuse(401, "UNAUTHORIZED");
  });
  await expect(apiSend("/api/things", {})).rejects.toThrow();
  expect(readToken()).toBe("second");
});

test("tells an unreachable server from other failures", () => {
  expect(describeError(new TypeError("Failed to fetch"))).toContain("does not answer");
  expect(describeError(new Error("secret detail"))).not.toContain("secret detail");
});
