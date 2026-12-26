import { describe, expect, it } from "vitest";
import { madeUpStrayWorkItem } from "./fixtures/strayWorkItem";
import { lastTouched, oreSentence, oreTitle, spillSentence, spillTitle } from "./strayWords";

describe("the words of spilled work items", (): void => {
  it("names the line they lie beside", (): void => {
    expect(spillTitle("Development")).toBe("Development · Spilled work items");
  });

  it("says how many lie there, carrying which label", (): void => {
    const SPILLED_WORK_ITEM_COUNT: number = 31;
    expect(spillSentence(SPILLED_WORK_ITEM_COUNT, "cat::dev")).toBe(
      "31 open, carrying the cat::dev label but no step of the line. The longest untouched first.",
    );
  });
});

describe("the words of an ore patch", (): void => {
  it("names the patch with a capital", (): void => {
    expect(oreTitle("support")).toBe("Ore · Support");
  });

  it("says how many are in it", (): void => {
    const PATCH_WORK_ITEM_COUNT: number = 193;
    expect(oreSentence(PATCH_WORK_ITEM_COUNT)).toBe("193 open, on no line, project by project. In each, the longest untouched first.");
  });
});

describe("lastTouched", (): void => {
  it("gives the day the work item was last touched", (): void => {
    expect(lastTouched(madeUpStrayWorkItem(1, { updated_at: "2026-11-03T09:30:00Z" }))).toBe("Last touched 2026-11-03");
  });
});
