// Pins every number of the layout: what `layoutFloor` gives for a set of floors must equal the layouts recorded in fixtures/recordedLayouts/.
// A missing recording is written; after a wanted change of the layout, run the tests once with RECORD_LAYOUT=1 to record it again.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { recordedFloors } from "./fixtures/recordedFloors";
import { layoutFloor } from "./floorLayout";
import type { FloorConfigurationWithSnapshot } from "./fixtures/madeUpFloor";

describe("layoutFloor against its recorded layouts", (): void => {
  it.each(Object.entries(recordedFloors))("lays the floor %s as recorded", (name: string, { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot): void => {
    const layoutAsJson: string = JSON.stringify(layoutFloor(floorConfiguration, floorSnapshot), null, 1);
    const recordedFile: string = fileURLToPath(new URL(`./fixtures/recordedLayouts/${name}.json`, import.meta.url));
    if (process.env.RECORD_LAYOUT === "1" || !existsSync(recordedFile)) {
      mkdirSync(dirname(recordedFile), { recursive: true });
      writeFileSync(recordedFile, `${layoutAsJson}\n`);
    }
    expect(JSON.parse(layoutAsJson)).toEqual(JSON.parse(readFileSync(recordedFile, "utf8")));
  });
});
