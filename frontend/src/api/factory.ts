// The client of GET /api/factory, typed with the types generated from Rust. It must not contain anything about other routes.
import type { Factory } from "./generated/Factory";

export async function fetchFactory(): Promise<Factory> {
  const response = await fetch("/api/factory");
  if (!response.ok) {
    throw new Error(`GET /api/factory answered ${response.status}`);
  }
  return (await response.json()) as Factory;
}
