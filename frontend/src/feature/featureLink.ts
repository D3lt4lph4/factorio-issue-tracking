// The address a feature card opens in GitLab. No state here.

/** The feature's address when it is a complete one (`https://…`); null without one, or for a path without its host. */
export function featureLink(webUrl: string | null): string | null {
  return webUrl !== null && /^https?:\/\//.test(webUrl) ? webUrl : null;
}
