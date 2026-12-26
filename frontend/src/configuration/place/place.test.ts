import { describe, expect, it } from "vitest";
import { twoFactoryConfiguration } from "../fixtures/twoFactoryConfiguration";
import { heldAtPlace, placeElementId, placeWithParents } from "./place";

describe("a place in the configuration", (): void => {
  it("leads through keys and list positions to what is held there", (): void => {
    const REVIEW_STEP_PLACE_COUNT: number = 2;
    expect(heldAtPlace(twoFactoryConfiguration(), ["lines", "development", "steps", 1, "place_count"])).toBe(REVIEW_STEP_PLACE_COUNT);
  });

  it("holds nothing below something that does not exist", (): void => {
    expect(heldAtPlace(twoFactoryConfiguration(), ["lines", "gone", "steps", 1])).toBeUndefined();
  });

  it("has the whole configuration as its last parent", (): void => {
    expect(placeWithParents(["lines", "bugs"])).toEqual([["lines", "bugs"], ["lines"], []]);
  });

  it("gets an id in the page that no space or slash of a key can break", (): void => {
    expect(placeElementId(["lines", "my line/2"])).toBe("place/lines/my%20line%2F2");
  });
});
