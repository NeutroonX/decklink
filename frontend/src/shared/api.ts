import type { Link, LinkFields, PageFields, View, Visits } from './types';

/** What is wrong with each field, in words for the owner. One of a hero card is `hero.0.title`. */
export type FieldProblems = Partial<Record<string, string>>;

type LinkChanges = Partial<LinkFields & Pick<Link, 'size' | 'hidden'>>;

/** The server said no. Without an answer at all, `status` is 0. */
export class ApiError extends Error {
  readonly status: number;
  readonly fields: FieldProblems;

  constructor(status: number, fields: FieldProblems = {}) {
    super(status ? `The server answered ${status}.` : 'The server did not answer.');
    this.status = status;
    this.fields = fields;
  }
}

/** In milliseconds. The server gives up after ten seconds, so by then the connection is broken. */
const LONGEST_WAIT = 15_000;

async function ask(method: string, path: string, body?: object): Promise<Response> {
  let response: Response;
  try {
    response = await fetch(`/console/api${path}`, {
      method,
      // A save goes on when the owner leaves the page.
      keepalive: true,
      signal: AbortSignal.timeout(LONGEST_WAIT),
      ...(body && {
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(body),
      }),
    });
  } catch {
    throw new ApiError(0);
  }

  if (!response.ok) {
    const answer: { errors?: FieldProblems } = await response.json().catch(() => ({}));
    throw new ApiError(response.status, answer.errors);
  }
  return response;
}

async function request(method: string, path: string, body?: object): Promise<void> {
  await ask(method, path, body);
}

export const createLink = (fields: LinkFields) => request('POST', '/links', fields);
export const updateLink = (id: number, changes: LinkChanges) =>
  request('PATCH', `/links/${id}`, changes);
export const deleteLink = (id: number) => request('DELETE', `/links/${id}`);
export const orderLinks = (ids: readonly number[]) => request('PUT', '/links/order', { ids });
export const changePage = (changes: Partial<PageFields>) => request('PATCH', '/page', changes);
/** Decides how visitors see the deck. */
export const showAs = (view: View) => request('PUT', '/view', { view });

/** How many came to the page. Today began at midnight where the owner is. */
export async function countVisits(now = new Date()): Promise<Visits> {
  const midnight = new Date(now).setHours(0, 0, 0, 0) / 1000;
  return (await ask('GET', `/visits?since=${midnight}`)).json();
}
