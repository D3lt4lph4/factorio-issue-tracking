import { type Mock, afterEach, describe, expect, it, vi } from "vitest";
import { askBackEnd, askBackEndForText } from "./askBackEnd";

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
    stubFetch(Response.json({ state: "running" }));
    expect(await askBackEnd("GET", "/api/sync")).toEqual({ state: "running" });
  });

  it("calls the path with the method", async () => {
    const fetchStub: Mock<() => Promise<Response>> = stubFetch(Response.json({}));
    await askBackEnd("POST", "/api/sync");
    expect(fetchStub).toHaveBeenCalledExactlyOnceWith("/api/sync", { method: "POST" });
  });

  it("throws the call with its status when the back end fails without a message", async () => {
    stubFetch(new Response("Bad gateway", { status: 502 }));
    await expect(askBackEnd("GET", "/api/floor")).rejects.toThrow("GET /api/floor answered 502");
  });

  it("throws the back end's own message when it sent one", async () => {
    stubFetch(Response.json({ error: "GitLab is not configured" }, { status: 409 }));
    await expect(askBackEnd("POST", "/api/sync")).rejects.toThrow("GitLab is not configured");
  });

  it("throws the network's error when the back end cannot be reached", async () => {
    const networkError: TypeError = new TypeError("Failed to fetch");
    vi.stubGlobal("fetch", vi.fn(async () => Promise.reject(networkError)));
    await expect(askBackEnd("GET", "/api/floor")).rejects.toBe(networkError);
  });
});

describe("askBackEndForText", () => {
  it("returns the text the back end answered", async () => {
    stubFetch(new Response("lines: {}\n"));
    expect(await askBackEndForText("/api/floor-configuration/factory.yaml")).toBe("lines: {}\n");
  });
});
