import { afterAll, beforeEach, describe, expect, mock, test } from 'bun:test';
import {
  ApiError,
  countVisits,
  createLink,
  deleteLink,
  orderLinks,
  changePage,
  showAs,
  updateLink,
} from '../src/shared/api';
import type { LinkFields } from '../src/shared/types';

const fields: LinkFields = {
  name: 'Reddit',
  url: 'https://www.reddit.com/user/you',
  label: 'Threads',
  symbol: 'robot',
};

const real = globalThis.fetch;
const fetchStub = mock<(path: string, options: RequestInit) => Promise<Response>>();
Object.assign(globalThis, { fetch: fetchStub });

beforeEach(() => {
  fetchStub.mockReset();
});

afterAll(() => {
  Object.assign(globalThis, { fetch: real });
});

const answer = (status: number, body?: object) => {
  fetchStub.mockResolvedValue(
    body ? Response.json(body, { status }) : new Response(null, { status }),
  );
};

/** The error a request ends with. */
const refusal = (request: Promise<void>) =>
  request.then(
    () => {
      throw new Error('the request went well');
    },
    (error: unknown) => error as ApiError,
  );

describe('a request', () => {
  test.each([
    ['adding a link', () => createLink(fields), 'POST', '/links', fields],
    [
      'changing a link',
      () => updateLink(2, { size: 'wide' }),
      'PATCH',
      '/links/2',
      { size: 'wide' },
    ],
    ['ordering the links', () => orderLinks([3, 1, 2]), 'PUT', '/links/order', { ids: [3, 1, 2] }],
    ['changing the page', () => changePage({ note: 'Hi' }), 'PATCH', '/page', { note: 'Hi' }],
    ['picking a view', () => showAs('grid'), 'PUT', '/view', { view: 'grid' }],
  ] as const)('for %s sends JSON', async (_, send, method, path, body) => {
    answer(200, {});
    await send();
    const [address, options] = fetchStub.mock.calls[0] ?? [];
    expect(address).toBe(`/console/api${path}`);
    expect(options).toMatchObject({
      method,
      keepalive: true,
      headers: { 'Content-Type': 'application/json' },
    });
    expect(JSON.parse(String(options?.body))).toEqual(body);
  });

  test('for removing a link has no body', async () => {
    answer(204);
    await deleteLink(2);
    const [address, options] = fetchStub.mock.calls[0] ?? [];
    expect(address).toBe('/console/api/links/2');
    expect(options?.method).toBe('DELETE');
    expect(options).not.toContainAnyKeys(['body', 'headers']);
  });
});

describe('when the server says no', () => {
  test('422 brings what is wrong with each field', async () => {
    const errors = { name: 'Give the link a name.', url: 'Use a web address.' };
    answer(422, { errors });
    const error = await refusal(createLink(fields));
    expect(error).toBeInstanceOf(ApiError);
    expect(error).toMatchObject({ status: 422, fields: errors });
  });

  test.each([
    [401, 'signed_out'],
    [404, 'not_found'],
    [409, 'conflict'],
  ])('%d only has its status', async (status, name) => {
    answer(status, { error: name });
    expect(await refusal(orderLinks([1]))).toMatchObject({ status, fields: {} });
  });

  test('an answer that is no JSON does not get in the way', async () => {
    fetchStub.mockResolvedValue(new Response('<h1>Bad gateway</h1>', { status: 502 }));
    expect(await refusal(deleteLink(1))).toMatchObject({ status: 502, fields: {} });
  });
});

test('without a network the status is 0', async () => {
  fetchStub.mockRejectedValue(new TypeError('Failed to fetch'));
  expect(await refusal(createLink(fields))).toMatchObject({ status: 0, fields: {} });
});

test('today starts at midnight where the owner is', async () => {
  const visits = { today: { visits: 2, people: 1 }, all: { visits: 9, people: 4 } };
  answer(200, visits);
  expect(await countVisits(new Date(2026, 11, 28, 18, 30, 15))).toEqual(visits);
  const midnight = new Date(2026, 11, 28).getTime() / 1000;
  expect(fetchStub.mock.calls[0]?.[0]).toBe(`/console/api/visits?since=${midnight}`);
});
