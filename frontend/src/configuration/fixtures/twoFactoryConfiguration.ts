// A written configuration for the tests: two factories, three lines with every kind of part, two clients, a check and the ore.
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import { FactoryFlow } from "../../api/servedList/FactoryFlow";
import { FeatureSourceKind } from "../../api/servedList/FeatureSourceKind";
import { Shipping } from "../../api/servedList/Shipping";
import { StepRequirement } from "../../api/servedList/StepRequirement";

export function twoFactoryConfiguration(): WrittenFloorConfiguration {
  return {
    gitlab: { groups: ["acme"], projects: ["acme/tools/deploy"] },
    features: { source: FeatureSourceKind.Epic },
    factories: [
      { name: "Main", zone: "A1" },
      { name: "Clients", zone: "B1", flows: FactoryFlow.Down },
    ],
    lines: {
      bugs: {
        name: "Client bugs",
        factory: "Main",
        main_label: "kind::bug",
        steps: [{ name: "Triage", label: "bug::triage", place_count: 2, expected_days: 1, requires: [] }],
        exits: [{ name: "Not a bug", label: "bug::not-a-bug" }],
        parked_tanks: [],
        feeds: "development",
      },
      support: {
        name: "Support",
        factory: "Clients",
        main_label: "cat::support",
        only: { client: "north" },
        ships_by: Shipping.Train,
        steps: [{ name: "Answer", label: "support::answer", place_count: 1, expected_days: 1.5, requires: [] }],
        exits: [],
        parked_tanks: [],
        ends_at: "answered",
      },
      development: {
        name: "Development",
        factory: "Main",
        main_label: "cat::dev",
        storage: { name: "Backlog", label: "dev::backlog", capacity: 150 },
        steps: [
          { name: "Doing", label: "dev::doing", place_count: 4, expected_days: 4, requires: [] },
          { name: "Review", label: "dev::review", place_count: 2, expected_days: 2, requires: [StepRequirement.MergeRequest, StepRequirement.Reviewer] },
        ],
        exits: [],
        parked_tanks: [{ name: "On hold", label: "dev::on-hold" }],
        ends_at: "released",
      },
    },
    main_label_priority: ["kind::bug", "cat::dev"],
    checks: [{ name: "Task identifier", applies_to: "development", pattern: "TASK-\\d+" }],
    ore: { factory: "Main" },
    clients: { north: { name: "North", label: "North", projects: [] }, south: { name: "South", projects: ["acme/south"] } },
  };
}
