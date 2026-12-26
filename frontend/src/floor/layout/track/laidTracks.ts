// The tracks of a floor laid along their routes, and the zone grid with its corridors widened for them.
import { layZoneGrid, type ZoneGrid } from "../zone/zoneGrid";
import type { CorridorRun } from "./corridor";
import { type CorridorLanes, assignLanes, countLanes, lanePositions } from "./corridorLanes";
import type { TrackedFactory } from "./gate";
import { layTrack, type TrackLayout } from "./trackLayout";
import type { TrackRoute } from "./trackRoute";

export interface LaidTracks {
  zoneGrid: ZoneGrid;
  /** One per route, in the same order. */
  trackLayouts: TrackLayout[];
}

export function layTracks(trackRoutes: TrackRoute[], trackedFactories: TrackedFactory[]): LaidTracks {
  const corridorLanes: CorridorLanes[] = assignLanes(trackRoutes);
  // The corridors are widened for the lanes that run in them, which moves the zones apart; only then does every lane have its place.
  const zoneGrid: ZoneGrid = layZoneGrid(trackedFactories, countLanes(corridorLanes));
  const lanePositionOfRun: Map<CorridorRun, number> = lanePositions(corridorLanes, zoneGrid);
  return { zoneGrid, trackLayouts: trackRoutes.map((trackRoute: TrackRoute): TrackLayout => layTrack(trackRoute, lanePositionOfRun, zoneGrid)) };
}
