// The words of the silo: how a rocket is named, the headline of the silo and one line per launched rocket.
// Pure TypeScript: no Vue, no drawing; the panel and the scene only print what these return.
import type { Rocket } from "../api/generated/Rocket";
import type { Silo } from "../api/generated/Silo";

const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/** "19 Dec" from a date or an instant written `2026-12-19…`; the day is the one written, not converted to a time zone. */
export function dayAndMonth(date: string): string {
  const [, month, day] = date.slice(0, 10).split("-");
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
export function siloHeadline(silo: Silo, released: number): string {
  return silo.loading ? `${rocketName(silo.loading)}: ${silo.loading.count} loaded` : `${released} released`;
}

/**
 * One line per launched rocket, in the order of the silo (the most recent first): "Launched 21 Nov: 141";
 * `verb` is what a train does instead ("Departed").
 */
export function launchLines(silo: Silo, verb = "Launched"): string[] {
  return silo.launched.map((rocket) =>
    rocket.title !== "" ? `${rocket.title}: ${rocket.count}` : `${verb} ${dayAndMonth(rocket.due_date)}: ${rocket.count}`,
  );
}
