// The words of the silo: how a rocket is named, the headline of the silo and one line per launched rocket.
import type { Rocket } from "../api/generated/Rocket";
import type { Silo } from "../api/generated/Silo";
import { writtenDay } from "../writtenDay";

const MONTHS: string[] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/** "19 Dec" from a date or an instant written `2026-12-19…`; the day is the one written, not converted to a time zone. */
export function dayAndMonth(date: string): string {
  const [, month, day]: string[] = writtenDay(date).split("-");
  return `${Number(day)} ${MONTHS[Number(month) - 1]}`;
}

/** The iteration's title, or "Sprint to 19 Dec" from its end date when it has none. */
export function rocketName(rocket: Rocket): string {
  return rocket.title !== "" ? rocket.title : `Sprint to ${dayAndMonth(rocket.due_date)}`;
}

/**
 * What the silo says first: the rocket being loaded and its count ("Sprint to 19 Dec: 86 loaded"),
 * or, without one, everything the line ever released ("1832 released").
 */
export function siloHeadline(silo: Silo, releasedWorkItemCount: number): string {
  return silo.loading_rocket ? `${rocketName(silo.loading_rocket)}: ${silo.loading_rocket.work_item_count} loaded` : `${releasedWorkItemCount} released`;
}

/** What the last launches call a rocket: the iteration's title or, when it has none, "Launched 21 Nov"; `verb` is what a train does instead ("Departed"). */
export function launchName(rocket: Rocket, verb: string): string {
  return rocket.title !== "" ? rocket.title : `${verb} ${dayAndMonth(rocket.due_date)}`;
}

/**
 * One line per launched rocket, in the order of the silo (the most recent first): "Launched 21 Nov: 141";
 * `verb` is what a train does instead ("Departed").
 */
export function launchLines(silo: Silo, verb: string = "Launched"): string[] {
  return silo.launched_rockets.map((rocket: Rocket): string => `${launchName(rocket, verb)}: ${rocket.work_item_count}`);
}
