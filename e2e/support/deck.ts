import { expect, type APIRequestContext } from '@playwright/test';
import { profile } from './server';

export type Link = {
  id: number;
  name: string;
  slug: string;
  url: string;
  label: string;
  symbol: string;
  size: 'small' | 'wide' | 'full';
  hidden: boolean;
  clicks: number;
};

type NewLink = Pick<Link, 'name' | 'url' | 'label' | 'symbol'>;

/** The links every test starts with, the same as after `decklink db seed`. */
export const examples = [
  { name: 'Instagram', url: 'https://www.instagram.com/', label: 'Photos', symbol: 'camera' },
  { name: 'Reddit', url: 'https://www.reddit.com/', label: 'Threads', symbol: 'robot' },
  { name: 'Goodreads', url: 'https://www.goodreads.com/', label: 'Books', symbol: 'book' },
] as const satisfies NewLink[];

/** The most that fits in a name and in the small text under it: 24 characters each. */
export const longest: NewLink = {
  name: 'The longest name allowed',
  url: 'https://example.com',
  label: 'With its longest subline',
  symbol: 'globe',
};

/** Wide letters take the most room for their number. */
const widest: NewLink = {
  name: 'MY WOODWORKING',
  url: 'https://wood.example.com',
  label: '',
  symbol: 'code',
};

/** Enough to fill the deck to twelve links, one for each symbol. */
const more: NewLink[] = [
  longest,
  widest,
  ...['play', 'music', 'film', 'game', 'pen', 'mail', 'chat'].map((symbol) => ({
    name: `My ${symbol}`,
    url: `https://${symbol}.example.com`,
    label: '',
    symbol,
  })),
];

/** The links as the server hands them to the arrange screen. */
export async function readDeck(owner: APIRequestContext): Promise<Link[]> {
  const page = await (await owner.get('/console')).text();
  const data = /<script[^>]*type="application\/json"[^>]*>(.*?)<\/script>/s.exec(page)?.[1];
  if (data === undefined) throw new Error('the arrange screen came without its data');
  return (JSON.parse(data) as { links: Link[] }).links;
}

export async function addLink(owner: APIRequestContext, link: NewLink): Promise<Link> {
  const answer = await owner.post('/console/api/links', { data: link });
  expect(answer.status()).toBe(201);
  return (await answer.json()) as Link;
}

/** Fills the deck to twelve links, and returns all names in their order. */
export async function fillDeck(owner: APIRequestContext): Promise<string[]> {
  for (const link of more) await addLink(owner, link);
  return [...examples, ...more].map(({ name }) => name);
}

export async function emptyDeck(owner: APIRequestContext): Promise<void> {
  for (const { id } of await readDeck(owner)) {
    const answer = await owner.delete(`/console/api/links/${id}`);
    expect(answer.status()).toBe(204);
  }
}

/** Decides how visitors see the deck. */
export async function showAs(owner: APIRequestContext, view: 'list' | 'grid'): Promise<void> {
  const answer = await owner.put('/console/api/view', { data: { view } });
  expect(answer.status()).toBe(204);
}

export type HeroCard = Pick<Link, 'url' | 'label' | 'symbol'> & {
  title: string;
  text: string;
  action: string;
};

/** Every field as long as it may be. */
export const longestHero: HeroCard = {
  label: 'WITH ALL 20 LETTERS.',
  title: 'The longest title that a card above the links can have today',
  text: 'A text that goes on for as long as the rules let it go on, which is a hundred and twenty characters for each one of thes',
  url: 'https://example.com/post',
  action: 'Read all of it on my other site',
  symbol: 'pen',
};

type Page = typeof profile & { hero: HeroCard[] };

async function changePage(owner: APIRequestContext, changes: Partial<Page>): Promise<void> {
  const answer = await owner.patch('/console/api/page', { data: changes });
  expect(answer.status()).toBe(204);
}

/** Puts these cards above the links. */
export const showHero = (owner: APIRequestContext, hero: HeroCard[]): Promise<void> =>
  changePage(owner, { hero });

/** Puts the deck back to a list of the example links, never visited, with the words of the profile. */
export async function resetDeck(owner: APIRequestContext): Promise<void> {
  await emptyDeck(owner);
  await showAs(owner, 'list');
  await changePage(owner, { ...profile, hero: [] });
  for (const link of examples) await addLink(owner, link);
}
