import { describe, expect, it } from "vitest";
import type { FloorPlan } from "../api/generated/FloorPlan";
import { configuredLine } from "./configuredLine";
import sampleFloorPlan from "./layout/fixtures/sampleFloorPlan.json";

const floorPlan: FloorPlan = sampleFloorPlan as FloorPlan;

describe("configuredLine", (): void => {
  it("is the line of the floor plan with the key", (): void => {
    expect(configuredLine(floorPlan, "bugs")?.name).toBe("Client bugs");
  });

  it("is undefined for a key the floor plan does not have", (): void => {
    expect(configuredLine(floorPlan, "gone")).toBeUndefined();
  });
});
