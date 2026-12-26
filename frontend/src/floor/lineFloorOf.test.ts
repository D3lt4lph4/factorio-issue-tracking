import { describe, expect, it } from "vitest";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import sampleFloor from "./layout/fixtures/sampleFloor.json";
import { lineFloorOf } from "./lineFloorOf";

const floorSnapshot: FloorSnapshot = sampleFloor as FloorSnapshot;

describe("lineFloorOf", (): void => {
  it("is what the snapshot holds of the line with the key", (): void => {
    const DEVELOPMENT_LINE_INDEX: number = 3;
    expect(lineFloorOf(floorSnapshot, "development")).toBe(floorSnapshot.line_floors[DEVELOPMENT_LINE_INDEX]);
  });

  it("is undefined for a line the snapshot does not have", (): void => {
    expect(lineFloorOf(floorSnapshot, "gone")).toBeUndefined();
  });
});
