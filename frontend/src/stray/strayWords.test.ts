import { describe, expect, it } from "vitest";
import type { StrayWorkItem } from "../api/generated/StrayWorkItem";
import { lastTouched, oreSentence, oreTitle, spillSentence, spillTitle } from "./strayWords";

const strayWorkItem: StrayWorkItem = {
  work_item_id: 1,
  iid: 1,
  project_path: "group/project",
  title: "Item 1",
  web_url: "https://gitlab.example/item",
  assignees: [],
  feature_ids: [],
  client_key: null,
  labels: ["cat::dev", "dev::Stale"],
  updated_at: "2026-11-03T09:30:00Z",
};

describe("the words of spilled work items", () => {
  it("names the line they lie beside", () => {
    expect(spillTitle("Development")).toBe("Development · Spilled work items");
  });

  it("says how many lie there, carrying which label", () => {
    expect(spillSentence(31, "cat::dev")).toBe(
      "31 open, carrying the cat::dev label without a step of the line, or a step of the line without it. The longest untouched first.",
    );
  });
});

describe("the words of an ore patch", () => {
  it("names the patch with a capital", () => {
    expect(oreTitle("support")).toBe("Ore · Support");
  });

  it("says how many are in it", () => {
    expect(oreSentence(193)).toBe("193 open, on no line, project by project. In each, the longest untouched first.");
  });
});

describe("lastTouched", () => {
  it("gives the day the work item was last touched", () => {
    expect(lastTouched(strayWorkItem)).toBe("Last touched 2026-11-03");
  });
});
