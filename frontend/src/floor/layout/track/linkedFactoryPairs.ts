// Which factories are linked by a track: the only place that decides it.
import type { Zone } from "../../../api/generated/Zone";
import { compareRowThenColumn } from "../zone/zoneOrder";

/** All that decides which factories are linked is the zone each stands in. */
interface FactoryAtZone {
  zone: Zone;
}

/**
 * The pairs of factories linked by a track, in the order of the chain, and in each pair the factory the chain reaches first.
 * The tracks are for show, so they only form one chain through all the factories: it starts at the first factory in the order of the zones (the
 * top row, from the left) and goes each time from the factory just reached to the closest one not yet in it. The distance between two factories is
 * the zone columns plus the zone rows between them; of several equally close, the first in the order of the zones is taken.
 */
export function linkedFactoryPairs<Factory extends FactoryAtZone>(factories: Factory[]): [Factory, Factory][] {
  const [topLeftFactory, ...otherFactories]: Factory[] = [...factories].sort(({ zone }: Factory, { zone: otherZone }: Factory): number => compareRowThenColumn(zone, otherZone));
  const factoryPairs: [Factory, Factory][] = [];
  let factoryJustReached: Factory = topLeftFactory!;
  let factoriesNotReached: Factory[] = otherFactories;
  while (factoriesNotReached.length > 0) {
    const closestFactory: Factory = closestTo(factoryJustReached, factoriesNotReached);
    factoryPairs.push([factoryJustReached, closestFactory]);
    factoriesNotReached = factoriesNotReached.filter((factory: Factory): boolean => factory !== closestFactory);
    factoryJustReached = closestFactory;
  }
  return factoryPairs;
}

/** The first of the closest ones. */
function closestTo<Factory extends FactoryAtZone>({ zone }: Factory, otherFactories: Factory[]): Factory {
  return otherFactories.reduce((closestFactory: Factory, factory: Factory): Factory => (zoneDistance(zone, factory.zone) < zoneDistance(zone, closestFactory.zone) ? factory : closestFactory));
}

function zoneDistance(zone: Zone, otherZone: Zone): number {
  return Math.abs(zone.column_number - otherZone.column_number) + Math.abs(zone.row_number - otherZone.row_number);
}
