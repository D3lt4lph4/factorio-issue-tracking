import { type Mock, afterEach, describe, expect, it, vi } from "vitest";
import { twoFactoryConfiguration } from "../configuration/fixtures/twoFactoryConfiguration";
import { ConfigurationSaveState } from "./ConfigurationSaveState";
import type { ConfigurationRefusal } from "./generated/ConfigurationRefusal";
import type { WrittenFloorConfiguration } from "./generated/WrittenFloorConfiguration";
import { HttpMethod } from "./HttpMethod";
import { saveWrittenFloorConfiguration } from "./writtenFloorConfiguration";

const writtenFloorConfiguration: WrittenFloorConfiguration = twoFactoryConfiguration();

const UNPROCESSABLE_STATUS: number = 422;
const INTERNAL_ERROR_STATUS: number = 500;

function stubFetch(response: Response): Mock<() => Promise<Response>> {
  const fetchStub: Mock<() => Promise<Response>> = vi.fn(async (): Promise<Response> => response);
  vi.stubGlobal("fetch", fetchStub);
  return fetchStub;
}

afterEach((): void => {
  vi.unstubAllGlobals();
});

describe("saveWrittenFloorConfiguration", (): void => {
  it("sends the configuration as JSON", async (): Promise<void> => {
    const fetchStub: Mock<() => Promise<Response>> = stubFetch(Response.json({}));
    await saveWrittenFloorConfiguration(writtenFloorConfiguration);
    expect(fetchStub).toHaveBeenCalledExactlyOnceWith("/api/floor-configuration/written", {
      method: HttpMethod.PUT,
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(writtenFloorConfiguration),
    });
  });

  it("returns the validated configuration once saved", async (): Promise<void> => {
    stubFetch(Response.json({ lines: [] }));
    expect(await saveWrittenFloorConfiguration(writtenFloorConfiguration)).toEqual({
      state: ConfigurationSaveState.Saved,
      floorConfiguration: { lines: [] },
    });
  });

  it("returns the faults of a refused configuration", async (): Promise<void> => {
    const configurationRefusal: ConfigurationRefusal = {
      error_message: "The configuration was not saved: it has faults.",
      placed_faults: [{ message: "the configuration has no line", place: ["lines"] }],
    };
    stubFetch(Response.json(configurationRefusal, { status: UNPROCESSABLE_STATUS }));
    expect(await saveWrittenFloorConfiguration(writtenFloorConfiguration)).toEqual({ state: ConfigurationSaveState.Refused, configurationRefusal });
  });

  it("throws when the back end could not store the configuration", async (): Promise<void> => {
    stubFetch(Response.json({ error_message: "The configuration could not be saved" }, { status: INTERNAL_ERROR_STATUS }));
    await expect(saveWrittenFloorConfiguration(writtenFloorConfiguration)).rejects.toThrow("could not be saved");
  });
});
