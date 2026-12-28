// The page is complete without this script. It adds the arrow keys, moves the hero cards, lights up
// the name of the machine, and tidies the address.

import { runHero } from './hero';

const cards = [...document.querySelectorAll<HTMLAnchorElement>('.link')];

/** The nearest card in the row above or below. In the list every row is one card. */
function acrossRows(from: HTMLAnchorElement, step: 1 | -1): HTMLAnchorElement | undefined {
  const rows = [...new Set(cards.map((card) => card.offsetTop))];
  const row = rows.at((rows.indexOf(from.offsetTop) + step) % rows.length);
  const middle = (card: HTMLAnchorElement) => card.offsetLeft + card.offsetWidth / 2;
  const distance = (card: HTMLAnchorElement) => Math.abs(middle(card) - middle(from));
  return cards
    .filter((card) => card.offsetTop === row)
    .toSorted((a, b) => distance(a) - distance(b))[0];
}

/** Where a key leads to from the focused card. Past either end it goes on at the other. */
function findTarget(key: string): HTMLAnchorElement | undefined {
  const index = cards.findIndex((card) => card === document.activeElement);
  const focused = cards[index];
  switch (key) {
    case 'ArrowRight':
      return cards[(index + 1) % cards.length];
    case 'ArrowLeft':
      return cards.at(Math.max(index, 0) - 1);
    case 'ArrowDown':
      return focused ? acrossRows(focused, 1) : cards[0];
    case 'ArrowUp':
      return focused ? acrossRows(focused, -1) : cards.at(-1);
    case 'Home':
      return cards[0];
    case 'End':
      return cards.at(-1);
  }
}

document.addEventListener('keydown', (event) => {
  if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
  const target = findTarget(event.key);
  if (!target) return;
  // Home and End scroll all the way as well, as on any page.
  if (event.key.startsWith('Arrow')) event.preventDefault();
  target.focus();
});

const hero = document.querySelector<HTMLElement>('.hero');
if (hero) runHero(hero);

document.addEventListener('click', ({ target }) => {
  if (!(target instanceof Element)) return;
  const name = target.closest('.base svg > .side, .base-word, .base-bar .wordmark');
  name?.closest('.base, .base-bar')?.classList.toggle('lit');
});

// The server has stored the choice in a cookie by now. Without cookies only the address has it.
if (navigator.cookieEnabled) {
  const address = new URL(location.href);
  address.searchParams.delete('theme');
  history.replaceState(history.state, '', address);
}
