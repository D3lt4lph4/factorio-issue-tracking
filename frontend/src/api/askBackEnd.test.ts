import { type Mock, afterEach, describe, expect, it, vi } from "vitest";
import { askBackEnd, askBackEndForText } from "./askBackEnd";
import { HttpMethod } from "./HttpMethod";
import { SyncRunState } from "./servedList/SyncRunState";

function stubFetch(response: Response): Mock<() => Promise<Response>> {
  const fetchStub: Mock<() => Promise<Response>> = vi.fn(async (): Promise<Response> => response);
  vi.stubGlobal("fetch", fetchStub);
  return fetchStub;
}

afterEach((): void => {
  vi.unstubAllGlobals();
});

describe("askBackEnd", (): void => {
  it("returns what the back end answered", async (): Promise<void> => {
    stubFetch(Response.json({ state: SyncRunState.Running }));
    expect(await askBackEnd(HttpMethod.GET, "/api/sync-runs/7")).toEqual({ state: SyncRunState.Running });
  });

  it("calls the path with the method", async (): Promise<void> => {
    const fetchStub: Mock<() => Promise<Response>> = stubFetch(Response.json({}));
    await askBackEnd(HttpMethod.POST, "/api/sync-runs");
    expect(fetchStub).toHaveBeenCalledExactlyOnceWith("/api/sync-runs", { method: HttpMethod.POST });
  });

  it("throws the call with its status when the back end fails without a message", async (): Promise<void> => {
    const BAD_GATEWAY_STATUS: number = 502;
    stubFetch(new Response("Bad gateway", { status: BAD_GATEWAY_STATUS }));
    await expect(askBackEnd(HttpMethod.GET, "/api/floor")).rejects.toThrow(`GET /api/floor answered ${BAD_GATEWAY_STATUS}`);
  });

  it("throws the back end's own message when it sent one", async (): Promise<void> => {
    const CONFLICT_STATUS: number = 409;
    stubFetch(Response.json({ error_message: "GitLab is not configured" }, { status: CONFLICT_STATUS }));
    await expect(askBackEnd(HttpMethod.POST, "/api/sync-runs")).rejects.toThrow("GitLab is not configured");
  });

  it("throws the network's error when the back end cannot be reached", async (): Promise<void> => {
    const networkError: TypeError = new TypeError("Failed to fetch");
    vi.stubGlobal("fetch", vi.fn(async (): Promise<never> => Promise.reject(networkError)));
    await expect(askBackEnd(HttpMethod.GET, "/api/floor")).rejects.toBe(networkError);
  });
});

describe("askBackEndForText", (): void => {
  it("returns the text the back end answered", async (): Promise<void> => {
    stubFetch(new Response("lines: {}\n"));
    expect(await askBackEndForText("/api/floor-configuration", "application/yaml")).toBe("lines: {}\n");
  });

  it("asks for the media type", async (): Promise<void> => {
    const fetchStub: Mock<() => Promise<Response>> = stubFetch(new Response(""));
    await askBackEndForText("/api/floor-configuration", "application/yaml");
    expect(fetchStub).toHaveBeenCalledExactlyOnceWith("/api/floor-configuration", {
      method: HttpMethod.GET,
      headers: { Accept: "application/yaml" },
    });
  });
});
