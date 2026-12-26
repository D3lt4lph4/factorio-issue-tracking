import { type Mock, afterEach, describe, expect, it, vi } from "vitest";
import { askBackEnd, askBackEndForText } from "./askBackEnd";
import { HttpMethod } from "./HttpMethod";
import { SyncRunState } from "./servedList/SyncRunState";

function stubFetch(response: Response): Mock<() => Promise<Response>> {
  const fetchStub: Mock<() => Promise<Response>> = vi.fn(async () => response);
  vi.stubGlobal("fetch", fetchStub);
  return fetchStub;
}

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("askBackEnd", () => {
  it("returns what the back end answered", async () => {
    stubFetch(Response.json({ state: SyncRunState.Running }));
    expect(await askBackEnd(HttpMethod.GET, "/api/sync")).toEqual({ state: SyncRunState.Running });
  });

  it("calls the path with the method", async () => {
    const fetchStub: Mock<() => Promise<Response>> = stubFetch(Response.json({}));
    await askBackEnd(HttpMethod.POST, "/api/sync");
    expect(fetchStub).toHaveBeenCalledExactlyOnceWith("/api/sync", { method: HttpMethod.POST });
  });

  it("throws the call with its status when the back end fails without a message", async () => {
    const BAD_GATEWAY_STATUS: number = 502;
    stubFetch(new Response("Bad gateway", { status: BAD_GATEWAY_STATUS }));
    await expect(askBackEnd(HttpMethod.GET, "/api/floor")).rejects.toThrow(`GET /api/floor answered ${BAD_GATEWAY_STATUS}`);
  });

  it("throws the back end's own message when it sent one", async () => {
    const CONFLICT_STATUS: number = 409;
    stubFetch(Response.json({ error: "GitLab is not configured" }, { status: CONFLICT_STATUS }));
    await expect(askBackEnd(HttpMethod.POST, "/api/sync")).rejects.toThrow("GitLab is not configured");
  });

  it("throws the network's error when the back end cannot be reached", async () => {
    const networkError: TypeError = new TypeError("Failed to fetch");
    vi.stubGlobal("fetch", vi.fn(async () => Promise.reject(networkError)));
    await expect(askBackEnd(HttpMethod.GET, "/api/floor")).rejects.toBe(networkError);
  });
});

describe("askBackEndForText", () => {
  it("returns the text the back end answered", async () => {
    stubFetch(new Response("lines: {}\n"));
    expect(await askBackEndForText("/api/floor-configuration/factory.yaml")).toBe("lines: {}\n");
  });
});
