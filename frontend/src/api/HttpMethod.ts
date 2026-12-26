import type { NamedMembers } from "../namedMembers";

/** The methods the page calls the back end with. */
export type HttpMethod = "GET" | "POST" | "PUT";
export const HttpMethod: NamedMembers<HttpMethod> = {
  GET: "GET",
  POST: "POST",
  PUT: "PUT",
};
