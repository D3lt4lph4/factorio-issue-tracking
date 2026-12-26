import { describe, expect, it } from "vitest";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import sampleFloor from "./layout/fixtures/sampleFloor.json";
import { lineFloorOf } from "./lineFloorOf";

const floorSnapshot: FloorSnapshot = sampleFloor as FloorSnapshot;

describe("lineFloorOf", () => {
  it("is what the snapshot holds of the line with the key", () => {
    expect(lineFloorOf(floorSnapshot, "development")).toBe(floorSnapshot.line_floors[3]);
  });

  it("is undefined for a line the snapshot does not have", () => {
    expect(lineFloorOf(floorSnapshot, "gone")).toBeUndefined();
  });
});
