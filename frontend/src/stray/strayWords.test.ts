import { describe, expect, it } from "vitest";
import type { StrayItem } from "../api/generated/StrayItem";
import { lastTouched, oreSentence, oreTitle, spillSentence, spillTitle } from "./strayWords";

const item: StrayItem = {
  work_item_id: 1,
  iid: 1,
  project_path: "group/project",
  title: "Item 1",
  web_url: "https://gitlab.example/item",
  assignees: [],
  labels: ["cat::dev", "dev::Stale"],
  updated_at: "2026-11-03T09:30:00Z",
};

describe("the words of spilled items", () => {
  it("names the line", () => {
    expect(spillTitle("Development")).toBe("Development · Spilled items");
  });

  it("says how many lie there and which label they carry", () => {
    expect(spillSentence(31, "cat::dev")).toBe(
      "31 open, carrying the cat::dev label and none of the line's steps. The longest untouched first.",
    );
  });
});

describe("the words of an ore patch", () => {
  it("names the patch with a capital", () => {
    expect(oreTitle("support")).toBe("Ore · Support");
    expect(oreTitle("No category")).toBe("Ore · No category");
  });

  it("says how many are in it", () => {
    expect(oreSentence(193)).toBe("193 open, on no line. The longest untouched first.");
  });
});

describe("lastTouched", () => {
  it("gives the day the item was last touched", () => {
    expect(lastTouched(item)).toBe("Last touched 2026-11-03");
  });
});
