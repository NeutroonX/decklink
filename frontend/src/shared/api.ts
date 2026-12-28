import type { Link, LinkFields } from './types';

/** What is wrong with each field, in words for the owner. */
export type FieldProblems = Partial<Record<keyof LinkFields, string>>;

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

async function request(method: string, path: string, body?: object): Promise<void> {
  let response: Response;
  try {
    response = await fetch(`/console/api/links${path}`, {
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
}

export const createLink = (fields: LinkFields) => request('POST', '', fields);
export const updateLink = (id: number, changes: LinkChanges) => request('PATCH', `/${id}`, changes);
export const deleteLink = (id: number) => request('DELETE', `/${id}`);
export const orderLinks = (ids: readonly number[]) => request('PUT', '/order', { ids });
