import { describe, expect, it } from "vitest";
import type { FloorConfiguration } from "../api/generated/FloorConfiguration";
import { configuredLine } from "./configuredLine";
import sampleFloorConfiguration from "./layout/fixtures/sampleFloorConfiguration.json";

const floorConfiguration: FloorConfiguration = sampleFloorConfiguration as FloorConfiguration;

describe("configuredLine", (): void => {
  it("is the line of the configuration with the key", (): void => {
    expect(configuredLine(floorConfiguration, "bugs")?.name).toBe("Client bugs");
  });

  it("is undefined for a key the configuration does not have", (): void => {
    expect(configuredLine(floorConfiguration, "gone")).toBeUndefined();
  });
});
