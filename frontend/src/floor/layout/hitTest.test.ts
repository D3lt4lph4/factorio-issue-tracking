import { describe, expect, it } from "vitest";
import type { Factory } from "../../api/generated/Factory";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import sampleFactory from "./fixtures/sampleFactory.json";
import sampleFloor from "./fixtures/sampleFloor.json";
import { layoutFloor } from "./floorLayout";
import { hitTest } from "./hitTest";

const layout = layoutFloor(sampleFactory as Factory, sampleFloor as FloorSnapshot);

describe("hitTest", () => {
  it("finds the work item under the tap, with its station", () => {
    const placed = layout.items.find((each) => each.on === "belt")!;
    expect(hitTest(layout, placed.centre)).toEqual({
      lineKey: placed.lineKey,
      stepLabel: placed.stepLabel,
      workItemId: placed.item.work_item_id,
    });
  });

  it("finds the station when the tap is on its body away from items", () => {
    const review = layout.stations.find((station) => station.step.label === "dev::review")!;
    const header = { x: review.rect.x + 0.2, y: review.rect.y + 0.2 };
    expect(hitTest(layout, header)).toEqual({ lineKey: "development", stepLabel: "dev::review", workItemId: null });
  });

  it("finds the station a belt leads into", () => {
    const belt = layout.belts.find((each) => each.stepLabel === "bug::triage")!;
    const middle = { x: belt.rect.x + belt.rect.w / 2, y: belt.rect.y + belt.rect.h / 2 };
    expect(hitTest(layout, middle)?.stepLabel).toBe("bug::triage");
  });

  it("finds nothing on the bare floor", () => {
    expect(hitTest(layout, { x: 0.1, y: 0.1 })).toBeNull();
  });

  it("finds the station instead of the item when items are not drawn", () => {
    const placed = layout.items.find((each) => each.on === "station")!;
    expect(hitTest(layout, placed.centre, 0, false)).toEqual({ lineKey: placed.lineKey, stepLabel: placed.stepLabel, workItemId: null });
  });
});
