import { type Mock, afterEach, describe, expect, it, vi } from "vitest";
import { ConfigurationSaveState } from "./ConfigurationSaveState";
import type { ConfigurationRefusal } from "./generated/ConfigurationRefusal";
import type { WrittenFloorConfiguration } from "./generated/WrittenFloorConfiguration";
import { HttpMethod } from "./HttpMethod";
import { FeatureSourceKind } from "./servedList/FeatureSourceKind";
import { saveWrittenFloorConfiguration } from "./writtenFloorConfiguration";

const writtenFloorConfiguration: WrittenFloorConfiguration = {
  gitlab: { groups: [], projects: [] },
  features: { source: FeatureSourceKind.Epic },
  factories: [{ name: "Main", zone: "A1" }],
  lines: {},
  checks: [],
  clients: {},
};

function stubFetch(response: Response): Mock<() => Promise<Response>> {
  const fetchStub: Mock<() => Promise<Response>> = vi.fn(async () => response);
  vi.stubGlobal("fetch", fetchStub);
  return fetchStub;
}

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("saveWrittenFloorConfiguration", () => {
  it("sends the configuration as JSON", async () => {
    const fetchStub: Mock<() => Promise<Response>> = stubFetch(Response.json({}));
    await saveWrittenFloorConfiguration(writtenFloorConfiguration);
    expect(fetchStub).toHaveBeenCalledExactlyOnceWith("/api/floor-configuration/written", {
      method: HttpMethod.PUT,
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(writtenFloorConfiguration),
    });
  });

  it("returns the validated configuration once saved", async () => {
    stubFetch(Response.json({ lines: [] }));
    expect(await saveWrittenFloorConfiguration(writtenFloorConfiguration)).toEqual({
      state: ConfigurationSaveState.Saved,
      floorConfiguration: { lines: [] },
    });
  });

  it("returns the faults of a refused configuration", async () => {
    const configurationRefusal: ConfigurationRefusal = {
      error: "The configuration was not saved: it has faults.",
      placed_faults: [{ message: "the configuration has no line", place: ["lines"] }],
    };
    stubFetch(Response.json(configurationRefusal, { status: 422 }));
    expect(await saveWrittenFloorConfiguration(writtenFloorConfiguration)).toEqual({ state: ConfigurationSaveState.Refused, configurationRefusal });
  });

  it("throws when the back end could not store the configuration", async () => {
    stubFetch(Response.json({ error: "The configuration could not be saved" }, { status: 500 }));
    await expect(saveWrittenFloorConfiguration(writtenFloorConfiguration)).rejects.toThrow("could not be saved");
  });
});
