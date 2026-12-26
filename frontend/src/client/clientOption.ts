// The value of the client select: "" for every work item, "any" for any client, "one:<key>" for one client.
import { ClientChoiceKind } from "../floor/ClientChoiceKind";
import type { ClientChoice } from "../floor/dimming";

export const ANY_CLIENT_OPTION: string = "any";
const ONE_CLIENT_OPTION_PREFIX: string = "one:";

export function optionValueOf(clientChoice: ClientChoice | null): string {
  if (clientChoice === null) {
    return "";
  }
  if (clientChoice.kind === ClientChoiceKind.Any) {
    return ANY_CLIENT_OPTION;
  }
  return `${ONE_CLIENT_OPTION_PREFIX}${clientChoice.key}`;
}

export function clientChoiceOf(optionValue: string): ClientChoice | null {
  if (optionValue === "") {
    return null;
  }
  if (optionValue === ANY_CLIENT_OPTION) {
    return { kind: ClientChoiceKind.Any };
  }
  return { kind: ClientChoiceKind.One, key: optionValue.slice(ONE_CLIENT_OPTION_PREFIX.length) };
}
