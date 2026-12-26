import { describe, expect, it } from "vitest";
import type { Point, Rect } from "../geometry";
import { countTrackCrossings } from "./trackCrossing";
import type { TrackLayout } from "./trackLayout";

/** Only the corners of a track count for its crossings. */
function trackOfCorners(cornerPoints: Point[]): TrackLayout {
  return { corners: cornerPoints } as TrackLayout;
}

function trackAround({ x, y, w, h }: Rect): TrackLayout {
  return trackOfCorners([
    { x, y },
    { x: x + w, y },
    { x: x + w, y: y + h },
    { x, y: y + h },
  ]);
}

const trackLayout: TrackLayout = trackAround({ x: 0, y: 0, w: 40, h: 40 });
const overlappingTrackLayout: TrackLayout = trackAround({ x: 20, y: 20, w: 40, h: 40 });
const distantTrackLayout: TrackLayout = trackAround({ x: 200, y: 200, w: 40, h: 40 });

describe("countTrackCrossings", (): void => {
  it("counts nothing on a track that only turns", (): void => {
    expect(countTrackCrossings([trackLayout])).toEqual({ crossingCountWithinFactories: 0, crossingCountBetweenFactories: 0 });
  });

  it("counts a track that crosses itself", (): void => {
    const trackLayoutInFigureOfEight: TrackLayout = trackOfCorners([
      { x: 0, y: 0 },
      { x: 20, y: 0 },
      { x: 20, y: 40 },
      { x: 40, y: 40 },
      { x: 40, y: 20 },
      { x: 0, y: 20 },
    ]);
    expect(countTrackCrossings([trackLayoutInFigureOfEight]).crossingCountWithinFactories).toBe(1);
  });

  it("counts a track and the next one of the chain as two tracks of one factory", (): void => {
    expect(countTrackCrossings([trackLayout, overlappingTrackLayout])).toEqual({ crossingCountWithinFactories: 2, crossingCountBetweenFactories: 0 });
  });

  it("counts tracks further apart in the chain as having no factory in common", (): void => {
    expect(countTrackCrossings([trackLayout, distantTrackLayout, overlappingTrackLayout])).toEqual({ crossingCountWithinFactories: 0, crossingCountBetweenFactories: 2 });
  });
});
