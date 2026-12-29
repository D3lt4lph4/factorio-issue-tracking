// The one way the page calls the back end.
import { HttpMethod } from "./HttpMethod";

/** The back end answered with a failed status. The message is the back end's own when it sent one, else the call and the status. */
export class FailedAnswerError extends Error {
  readonly status: number;
  /** What the back end answered, read from JSON; null when it was not JSON. */
  readonly answer: unknown;

  constructor(message: string, status: number, answer: unknown) {
    super(message);
    this.name = "FailedAnswerError";
    this.status = status;
    this.answer = answer;
  }
}

/** The back end's answer to `method path`, with `sentBody` sent as JSON when given. On a failed status, throws a `FailedAnswerError`. */
export async function askBackEnd<Answer>(
  method: HttpMethod,
  path: string,
  sentBody?: object,
): Promise<Answer> {
  const response: Response = await succeededResponse(path, requestWith(method, sentBody));
  return (await response.json()) as Answer;
}

/** The back end's answer to `GET path` as a text of the media type asked for. On a failed status, throws a `FailedAnswerError`. */
export async function askBackEndForText(path: string, mediaType: string): Promise<string> {
  const response: Response = await succeededResponse(path, { method: HttpMethod.GET, headers: { Accept: mediaType } });
  return response.text();
}

function requestWith(method: HttpMethod, sentBody: object | undefined): RequestInit {
  if (sentBody === undefined) {
    return { method };
  }
  return { method, headers: { "Content-Type": "application/json" }, body: JSON.stringify(sentBody) };
}

/** What the back end sends with a failed status, when it says why. */
interface FailedAnswer {
  error_message?: string;
}

async function succeededResponse(path: string, request: RequestInit): Promise<Response> {
  const response: Response = await fetch(path, request);
  if (!response.ok) {
    const failure: FailedAnswer | null = (await response.json().catch((): null => null)) as FailedAnswer | null;
    const message: string = failure?.error_message ?? `${request.method} ${path} answered ${response.status}`;
    throw new FailedAnswerError(message, response.status, failure);
  }
  return response;
}
