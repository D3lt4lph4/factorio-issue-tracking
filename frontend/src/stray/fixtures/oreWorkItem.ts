import type { OreWorkItem } from "../../api/generated/OreWorkItem";
import { NoLineReasonKind } from "../../api/servedList/NoLineReasonKind";
import { madeUpStrayWorkItem } from "./strayWorkItem";

/** A made-up work item of the ore: as a made-up stray one, held by no line for carrying no main label, unless the test says otherwise. */
export function madeUpOreWorkItem(workItemId: number, saidByTest: Partial<OreWorkItem> = {}): OreWorkItem {
  return { ...madeUpStrayWorkItem(workItemId), no_line_reason: { kind: NoLineReasonKind.NoMainLabel }, ...saidByTest };
}
