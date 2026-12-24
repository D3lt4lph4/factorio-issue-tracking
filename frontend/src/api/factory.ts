// The client of GET /api/factory, typed with the types generated from Rust. It must not contain anything about other routes.
import { askBackEnd } from "./askBackEnd";
import type { Factory } from "./generated/Factory";

export function fetchFactory(): Promise<Factory> {
  return askBackEnd("GET", "/api/factory");
}
