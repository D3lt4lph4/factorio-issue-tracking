// The words of the stray panel: its title and first sentence for spilled items, for a parked tank and for an ore patch, and when an item was last touched.
import type { StrayWorkItem } from "../api/generated/StrayWorkItem";
import { writtenDay } from "../writtenDay";

/** "Development · Spilled work items" */
export function spillTitle(lineName: string): string {
  return `${lineName} · Spilled work items`;
}

/** Why the items lie beside the line, naming its main label. */
export function spillSentence(spilledWorkItemCount: number, mainLabel: string): string {
  return `${spilledWorkItemCount} open, carrying the ${mainLabel} label but no step of the line. The longest untouched first.`;
}

/** "Support · Out of scope" */
export function parkedTitle(lineName: string, tankName: string): string {
  return `${lineName} · ${tankName}`;
}

/** Why the items are in the tank, naming its label. */
export function parkedSentence(parkedWorkItemCount: number, label: string): string {
  return `${parkedWorkItemCount} open, set aside with the ${label} label to be handled later. The longest untouched first.`;
}

/** "Ore · Mobile" */
export function oreTitle(patchName: string): string {
  return `Ore · ${patchName.charAt(0).toUpperCase()}${patchName.slice(1)}`;
}

export function oreSentence(oreWorkItemCount: number): string {
  return `${oreWorkItemCount} open, on no line, project by project. In each, the longest untouched first.`;
}

/** "Last touched 2026-11-03": the day as GitLab wrote it, not converted to a time zone. */
export function lastTouched(strayWorkItem: StrayWorkItem): string {
  return `Last touched ${writtenDay(strayWorkItem.updated_at)}`;
}
