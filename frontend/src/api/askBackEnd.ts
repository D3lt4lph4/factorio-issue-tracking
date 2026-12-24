// The one way the page calls the back end.

/** The back end's answer to `method path`. On a failed status, throws the back end's own message when it sent one, else the call and the status. */
export async function askBackEnd<Answer>(method: "GET" | "POST", path: string): Promise<Answer> {
  const response = await fetch(path, { method });
  if (!response.ok) {
    const failure = (await response.json().catch(() => null)) as { error?: string } | null;
    throw new Error(failure?.error ?? `${method} ${path} answered ${response.status}`);
  }
  return (await response.json()) as Answer;
}
