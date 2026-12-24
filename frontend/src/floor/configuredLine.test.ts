import { describe, expect, it } from "vitest";
import type { Factory } from "../api/generated/Factory";
import { configuredLine } from "./configuredLine";
import sampleFactory from "./layout/fixtures/sampleFactory.json";

const factory = sampleFactory as Factory;

describe("configuredLine", () => {
  it("is the line of the configuration with the key", () => {
    expect(configuredLine(factory, "bugs")?.name).toBe("Client bugs");
  });

  it("is undefined for a key the configuration does not have", () => {
    expect(configuredLine(factory, "gone")).toBeUndefined();
  });
});
