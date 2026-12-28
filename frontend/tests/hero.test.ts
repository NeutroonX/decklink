import { expect, test } from 'bun:test';
import { HeroDraft } from '../src/console/hero.svelte';
import type { Art } from '../src/shared/types';

const art = { symbols: { substack: { label: 'Substack' } } } as Art;

test('a new card takes its symbol and its button from the address', () => {
  const card = new HeroDraft(art);
  expect(card.fields).toMatchObject({ symbol: 'globe', action: '' });
  card.url = 'https://you.substack.com/p/one';
  expect(card.fields).toMatchObject({ symbol: 'substack', action: 'Open on Substack' });
});

test('what the owner picked or typed stays, even when it is nothing', () => {
  const card = new HeroDraft(art);
  card.picked = 'pen';
  card.typedAction = '';
  card.url = 'https://you.substack.com/p/one';
  expect(card.fields).toMatchObject({ symbol: 'pen', action: '' });
});

test('a stored card is sent back as it was', () => {
  const stored = {
    label: 'LATEST POST',
    title: 'One',
    text: 'Short',
    url: 'https://you.substack.com/p/one',
    action: 'Read it',
    symbol: 'book',
  } as const;
  expect(new HeroDraft(art, stored).fields).toEqual(stored);
});
