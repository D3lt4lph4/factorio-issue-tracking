// Pins every number of the layout: what `layoutFloor` gives for a set of floors must equal the layouts recorded in fixtures/recordedLayouts/.
// A missing recording is written; after a wanted change of the layout, run the tests once with RECORD_LAYOUT=1 to record it again.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import type { Factory } from "../../api/generated/Factory";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import { everyPartFloor, type FactoryWithFloor } from "./fixtures/everyPartFloor";
import sampleFactory from "./fixtures/sampleFactory.json";
import sampleFloor from "./fixtures/sampleFloor.json";
import { stressSnapshot } from "./fixtures/stressSnapshot";
import { layoutFloor } from "./floorLayout";

const factory = sampleFactory as Factory;

/** The recorded floors, by the name of their file. */
const floors: Record<string, FactoryWithFloor> = {
  sample: { factory, floorSnapshot: sampleFloor as FloorSnapshot },
  stress: { factory, floorSnapshot: stressSnapshot(factory) },
  threeFactories: everyPartFloor({ mainLines: true, columnsDown: true, columnsUp: true, ore: true }),
  mainAndColumnsDown: everyPartFloor({ mainLines: true, columnsDown: true, columnsUp: false, ore: false }),
  mainAndColumnsUp: everyPartFloor({ mainLines: true, columnsDown: false, columnsUp: true, ore: true }),
  columnsDownAndUp: everyPartFloor({ mainLines: false, columnsDown: true, columnsUp: true, ore: false }),
  columnsDownOnly: everyPartFloor({ mainLines: false, columnsDown: true, columnsUp: false, ore: false }),
  oreAndColumns: everyPartFloor({ mainLines: false, columnsDown: true, columnsUp: true, ore: true }),
};

describe("layoutFloor against its recorded layouts", () => {
  it.each(Object.entries(floors))("lays the floor %s as recorded", (name, { factory, floorSnapshot }) => {
    const layoutAsJson = JSON.stringify(layoutFloor(factory, floorSnapshot), null, 1);
    const recordedFile = fileURLToPath(new URL(`./fixtures/recordedLayouts/${name}.json`, import.meta.url));
    if (process.env.RECORD_LAYOUT === "1" || !existsSync(recordedFile)) {
      mkdirSync(dirname(recordedFile), { recursive: true });
      writeFileSync(recordedFile, `${layoutAsJson}\n`);
    }
    expect(JSON.parse(layoutAsJson)).toEqual(JSON.parse(readFileSync(recordedFile, "utf8")));
  });
});
