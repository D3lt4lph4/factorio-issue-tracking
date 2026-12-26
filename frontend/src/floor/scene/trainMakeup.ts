// What the train of a track is made of: which cars, one behind the other, and where its middle is when it stands at each of its stops. Pure
// arithmetic along the track, in pixels: no drawing.
import type { TrackLayout, TrackStop } from "../layout/track/trackLayout";
import type { WagonStop } from "../layout/track/tracksInsideFactory";
import { TILE } from "./floorPalette";
import type { PathPoint, TrackPath } from "./trackPath";
import { TrainCarKind } from "./TrainCarKind";
import { TravelDirection } from "./TravelDirection";

export const WAGON_LENGTH: number = 3.6 * TILE;
export const ENGINE_LENGTH: number = 4.8 * TILE;
export const COUPLING_LENGTH: number = 0.35 * TILE;
/** Crates along a full wagon; two abreast. */
export const CRATE_ROW_COUNT: number = 8;
/** The wagons of a train that serves no platform of a column. */
const FREIGHT_WAGON_COUNT: number = 4;
/** How long a tank wagon should be, as a share of an open wagon: as many are coupled in as fit best at this length. */
const TANK_WAGON_LENGTH_SHARE: number = 0.8;

/** `distanceAhead` is how far ahead of the train's middle the car's centre is, along the track. */
export type TrainCar =
  | { kind: typeof TrainCarKind.Engine; distanceAhead: number }
  | { kind: typeof TrainCarKind.Wagon; distanceAhead: number; crateRowCount: number }
  | { kind: typeof TrainCarKind.TankWagon; distanceAhead: number; length: number };

/** A train and its two stops, the one it starts from first. */
export interface TrainMakeup {
  /** From the back to the front. */
  trainCars: TrainCar[];
  /** How far along the track the train's middle is at each stop. */
  stopDistances: [number, number];
  /** The stop is along the platforms of a factory of columns, not in a yard nor in a factory of columns that all ship by rocket. */
  servesPlatforms: [boolean, boolean];
}

/** The wagons serving the platforms of one stop, with the tank wagons between them. */
interface WagonSection {
  /** `distanceAhead` measured from the middle of the platforms when the train stands there. */
  sectionTrainCars: TrainCar[];
  /** Of the centres of the first and of the last wagon, from that middle. */
  frontDistance: number;
  backDistance: number;
}

/**
 * A train has one open wagon per platform it serves, filled according to what the train of that line carries, and an engine in front. Where it stops
 * along platforms in both its factories it has a section of wagons for each: those for its first stop come right behind the engine, and at
 * each stop the section made for it stands along the platforms. A train that serves no platform, between
 * yards or factories of columns that all ship by rocket, pulls four empty wagons.
 */
export function trainMakeup({ stops }: TrackLayout, trackPath: TrackPath): TrainMakeup {
  const startsAtSecondStop: boolean = stops[0].wagonStops.length === 0 && stops[1].wagonStops.length > 0;
  const [firstTrackStop, secondTrackStop]: [TrackStop, TrackStop] = startsAtSecondStop ? [stops[1], stops[0]] : stops;
  const firstPointDistance: number = distanceOfPoint(firstTrackStop, trackPath);
  const secondPointDistance: number = distanceOfPoint(secondTrackStop, trackPath);
  if (firstTrackStop.wagonStops.length === 0) {
    return { trainCars: freightCars(), stopDistances: [firstPointDistance, secondPointDistance], servesPlatforms: [false, false] };
  }
  const firstWagonSection: WagonSection = wagonSection(firstTrackStop, trackPath);
  const engineTrainCar: TrainCar = { kind: TrainCarKind.Engine, distanceAhead: firstWagonSection.frontDistance + WAGON_LENGTH / 2 + COUPLING_LENGTH + ENGINE_LENGTH / 2 };
  if (secondTrackStop.wagonStops.length === 0) {
    return {
      trainCars: fromBackToFront([...firstWagonSection.sectionTrainCars, engineTrainCar]),
      stopDistances: [firstPointDistance, secondPointDistance],
      servesPlatforms: [true, false],
    };
  }
  const secondWagonSection: WagonSection = wagonSection(secondTrackStop, trackPath);
  // How far ahead of the train's middle the middle of the second section is.
  const secondSectionAhead: number = firstWagonSection.backDistance - WAGON_LENGTH - COUPLING_LENGTH - secondWagonSection.frontDistance;
  const secondSectionTrainCars: TrainCar[] = secondWagonSection.sectionTrainCars.map((sectionTrainCar: TrainCar): TrainCar => ({ ...sectionTrainCar, distanceAhead: sectionTrainCar.distanceAhead + secondSectionAhead }));
  return {
    trainCars: fromBackToFront([...secondSectionTrainCars, ...firstWagonSection.sectionTrainCars, engineTrainCar]),
    stopDistances: [firstPointDistance, secondPointDistance - secondSectionAhead],
    servesPlatforms: [true, true],
  };
}

function distanceOfPoint({ at }: TrackStop, trackPath: TrackPath): number {
  return trackPath.distanceOf({ x: at.x * TILE, y: at.y * TILE });
}

function fromBackToFront(trainCars: TrainCar[]): TrainCar[] {
  return trainCars.sort((trainCar: TrainCar, otherCar: TrainCar): number => trainCar.distanceAhead - otherCar.distanceAhead);
}

function freightCars(): TrainCar[] {
  const trainLength: number = FREIGHT_WAGON_COUNT * (WAGON_LENGTH + COUPLING_LENGTH) + ENGINE_LENGTH;
  const freightTrainCars: TrainCar[] = Array.from({ length: FREIGHT_WAGON_COUNT }, (_: undefined, wagonPosition: number): TrainCar => ({
    kind: TrainCarKind.Wagon,
    distanceAhead: -trainLength / 2 + WAGON_LENGTH / 2 + wagonPosition * (WAGON_LENGTH + COUPLING_LENGTH),
    crateRowCount: 0,
  }));
  return [...freightTrainCars, { kind: TrainCarKind.Engine, distanceAhead: trainLength / 2 - ENGINE_LENGTH / 2 }];
}

function wagonSection(trackStop: TrackStop, trackPath: TrackPath): WagonSection {
  const { at, wagonStops }: TrackStop = trackStop;
  const travelDirection: TravelDirection = travelDirectionAlongPlatforms(trackStop, trackPath);
  const distanceAheadOf = ({ centreX }: WagonStop): number => distanceAheadOfMiddle({ centreX, middleX: at.x, travelDirection }) * TILE;
  const wagonStopsFromBack: WagonStop[] = travelDirection === TravelDirection.Right ? wagonStops : [...wagonStops].reverse();
  const largestLoadedWorkItemCount: number = Math.max(1, ...wagonStops.map(({ loadedWorkItemCount }: WagonStop): number => loadedWorkItemCount));
  const wagonTrainCars: TrainCar[] = wagonStopsFromBack.map((wagonStop: WagonStop): TrainCar => ({
    kind: TrainCarKind.Wagon,
    distanceAhead: distanceAheadOf(wagonStop),
    crateRowCount: crateRowCount(wagonStop.loadedWorkItemCount, largestLoadedWorkItemCount),
  }));
  const wagonDistances: number[] = wagonTrainCars.map(({ distanceAhead }: TrainCar): number => distanceAhead);
  const tankTrainCars: TrainCar[] = wagonDistances.slice(1).flatMap((wagonDistance: number, position: number): TrainCar[] => tankWagonsBetween(wagonDistances[position]!, wagonDistance));
  return { sectionTrainCars: [...wagonTrainCars, ...tankTrainCars], frontDistance: wagonDistances.at(-1)!, backDistance: wagonDistances[0]! };
}

function travelDirectionAlongPlatforms(trackStop: TrackStop, trackPath: TrackPath): TravelDirection {
  const { angle }: PathPoint = trackPath.at(distanceOfPoint(trackStop, trackPath));
  return Math.cos(angle) < 0 ? TravelDirection.Left : TravelDirection.Right;
}

/** How far ahead of the middle of the platforms a wagon is, for a train travelling that way; negative behind it. */
function distanceAheadOfMiddle({ centreX, middleX, travelDirection }: { centreX: number; middleX: number; travelDirection: TravelDirection }): number {
  return travelDirection === TravelDirection.Right ? centreX - middleX : middleX - centreX;
}

/** The fullest wagon is full, and a wagon that carries anything shows it. */
function crateRowCount(loadedWorkItemCount: number, largestLoadedWorkItemCount: number): number {
  return loadedWorkItemCount > 0 ? Math.max(1, Math.round((loadedWorkItemCount / largestLoadedWorkItemCount) * CRATE_ROW_COUNT)) : 0;
}

/** They fill the room between the wagons of two platforms, so that the train is one string of close cars. */
function tankWagonsBetween(wagonDistanceBehind: number, wagonDistanceAhead: number): TrainCar[] {
  const roomStartDistance: number = wagonDistanceBehind + WAGON_LENGTH / 2;
  const roomLength: number = wagonDistanceAhead - WAGON_LENGTH / 2 - roomStartDistance;
  const tankWagonCount: number = Math.round((roomLength - COUPLING_LENGTH) / (WAGON_LENGTH * TANK_WAGON_LENGTH_SHARE + COUPLING_LENGTH));
  const length: number = (roomLength - (tankWagonCount + 1) * COUPLING_LENGTH) / tankWagonCount;
  return Array.from({ length: tankWagonCount }, (_: undefined, tankPosition: number): TrainCar => ({
    kind: TrainCarKind.TankWagon,
    distanceAhead: roomStartDistance + COUPLING_LENGTH + tankPosition * (length + COUPLING_LENGTH) + length / 2,
    length,
  }));
}
