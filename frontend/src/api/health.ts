// The client of GET /api/health. It must not contain anything about other routes.
export interface Health {
  status: string;
}

export async function fetchHealth(): Promise<Health> {
  const response = await fetch("/api/health");
  if (!response.ok) {
    throw new Error(`GET /api/health answered ${response.status}`);
  }
  return (await response.json()) as Health;
}
