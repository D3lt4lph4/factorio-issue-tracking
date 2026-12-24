// The value of the client select: "" for every work item, "any" for any client, "one:<key>" for one client.
import type { ClientChoice } from "../floor/dimming";

export function optionValueOf(clientChoice: ClientChoice | null): string {
  if (clientChoice === null) {
    return "";
  }
  if (clientChoice.kind === "any") {
    return "any";
  }
  return `one:${clientChoice.key}`;
}

export function clientChoiceOf(optionValue: string): ClientChoice | null {
  if (optionValue === "") {
    return null;
  }
  if (optionValue === "any") {
    return { kind: "any" };
  }
  return { kind: "one", key: optionValue.slice("one:".length) };
}
