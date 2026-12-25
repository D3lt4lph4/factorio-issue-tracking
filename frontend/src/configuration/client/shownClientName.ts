import type { WrittenClient } from "../../api/generated/WrittenClient";

/** The name of the client; its key while it has none. */
export function shownClientName(clientKey: string, writtenClient: WrittenClient): string {
  return writtenClient.name === "" ? clientKey : writtenClient.name;
}
