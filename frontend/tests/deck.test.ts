import { afterAll, afterEach, beforeEach, expect, jest, mock, test } from 'bun:test';
import { Deck } from '../src/console/deck.svelte';
import type { Link } from '../src/shared/types';

const link = (id: number, name: string): Link => ({
  id,
  name,
  slug: name.toLowerCase(),
  url: 'https://example.com/',
  label: '',
  symbol: 'globe',
  size: 'small',
  hidden: false,
  clicks: 0,
});
const links = [link(1, 'Instagram'), link(2, 'Reddit'), link(3, 'Goodreads')];

const real = {
  fetch: globalThis.fetch,
  location: globalThis.location,
  sessionStorage: globalThis.sessionStorage,
};
const fetchStub = mock<(path: string, options: RequestInit) => Promise<Response>>();
const reload = mock<() => void>();
const assign = mock<(address: string) => void>();
const notes = new Map<string, string>();
Object.assign(globalThis, {
  fetch: fetchStub,
  location: { assign, reload },
  sessionStorage: {
    getItem: (key: string) => notes.get(key) ?? null,
    setItem: (key: string, value: string) => notes.set(key, value),
    removeItem: (key: string) => notes.delete(key),
  },
});

let deck: Deck;

beforeEach(() => {
  jest.useFakeTimers();
  fetchStub.mockReset();
  reload.mockReset();
  assign.mockReset();
  notes.clear();
  answer(204);
  deck = new Deck(links, 'list');
});

afterEach(() => {
  jest.useRealTimers();
});

afterAll(() => {
  Object.assign(globalThis, real);
});

/** What the server answers from now on. */
function answer(status: number) {
  fetchStub.mockImplementation(async () => new Response(null, { status }));
}

/** Longer than everything that waits. */
const settled = () => jest.advanceTimersByTimeAsync(1000);
const order = () => deck.links.map(({ name }) => name);
const sent = () =>
  fetchStub.mock.calls.map(([path, { method, body }]) => [
    `${method} ${path.replace('/console/api', '')}`,
    JSON.parse(String(body)),
  ]);

test('a step moves a card, says where it went and saves the order', () => {
  deck.step(1, 1);
  expect(order()).toEqual(['Reddit', 'Instagram', 'Goodreads']);
  expect(deck.news).toBe('Instagram, place 2 of 3');
  expect(sent()).toEqual([['PUT /links/order', { ids: [2, 1, 3] }]]);
});

test('a card at either end stays there', () => {
  deck.step(1, -1);
  deck.step(3, 1);
  expect(deck.links).toEqual(links);
  expect(fetchStub).not.toHaveBeenCalled();
});

test('a card that is dropped where it was is not saved', () => {
  deck.place(0, 2);
  deck.place(2, 0);
  deck.saveOrder(1);
  expect(fetchStub).not.toHaveBeenCalled();
  expect(deck.news).toBe('');
});

test('quick steps are saved together', async () => {
  deck.step(1, 1);
  deck.step(1, 1);
  deck.step(1, -1);
  deck.step(3, -1);
  await settled();
  expect(sent()).toEqual([
    ['PUT /links/order', { ids: [2, 1, 3] }],
    ['PUT /links/order', { ids: [2, 3, 1] }],
  ]);
});

test('the width goes round and is saved for each card', async () => {
  const first = () => deck.links[0] ?? link(0, 'nothing');
  deck.resize(first());
  expect(first().size).toBe('wide');
  expect(deck.news).toBe('Instagram, wide');
  await settled();
  deck.resize(first());
  deck.resize(first());
  await settled();
  expect(first().size).toBe('small');
  expect(sent()).toEqual([
    ['PATCH /links/1', { size: 'wide' }],
    ['PATCH /links/1', { size: 'full' }],
    ['PATCH /links/1', { size: 'small' }],
  ]);
});

test('a view is saved once, for all visitors', async () => {
  deck.show('list');
  expect(fetchStub).not.toHaveBeenCalled();
  deck.show('grid');
  expect(deck.view).toBe('grid');
  await settled();
  expect(sent()).toEqual([['PUT /view', { view: 'grid' }]]);

  answer(500);
  deck.show('list');
  await settled();
  expect(deck.view).toBe('grid');
});

test('a failed save puts the deck back to what the server has', async () => {
  deck.step(1, 1);
  await settled();
  answer(500);
  deck.step(3, -1);
  deck.resize(link(2, 'Reddit'));
  await settled();
  expect(order()).toEqual(['Reddit', 'Instagram', 'Goodreads']);
  expect(deck.links.every(({ size }) => size === 'small')).toBe(true);
  expect(deck.problem).toBe('That did not save, so the deck is back as it was.');

  answer(204);
  deck.step(3, -1);
  expect(deck.problem).toBe('');
  await settled();
  expect(order()).toEqual(['Reddit', 'Goodreads', 'Instagram']);
  expect(sent().at(-1)).toEqual(['PUT /links/order', { ids: [2, 3, 1] }]);
});

test.each([404, 409])('after %d the deck is loaded again and says why, once', async (status) => {
  answer(status);
  deck.step(1, 1);
  await settled();
  expect(reload).toHaveBeenCalledTimes(1);
  const sentence = 'The deck was changed in another window, so it was loaded again.';
  expect(new Deck(links, 'list').problem).toBe(sentence);
  expect(new Deck(links, 'list').problem).toBe('');
});

test('after 401 the login page follows', async () => {
  answer(401);
  deck.step(1, 1);
  await settled();
  expect(assign.mock.calls).toEqual([['/console/login']]);
  expect(reload).not.toHaveBeenCalled();
});
