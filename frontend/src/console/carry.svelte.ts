import { placeUnderPointer, type Measures, type Point } from '../shared/layout';
import type { Deck } from './deck.svelte';
import { settle, visibleBottom } from './motion';

/** How far a pressed pointer moves, in pixels, before it takes the card along. */
const SLACK = 4;
/** So close to the top or bottom of the window, in pixels, a carried card scrolls the page. */
const EDGE = 72;
/** How fast it does that at most, in pixels per millisecond. */
const SPEED = 0.9;

type DeckPointerEvent = PointerEvent & { currentTarget: HTMLElement };

interface Hold {
  id: number;
  pointerId: number;
  /** Where the pointer came down and where it is now, in the window. */
  start: Point;
  pointer: Point;
  /** The point the card is held at, from 0 to 1 across and down. */
  at: Point;
  card: HTMLElement;
  deck: HTMLElement;
  measures: Measures;
}

/**
 * Lets a pointer pick a card and carry it to another place. The card follows the pointer and the
 * others make room. A mouse takes a card anywhere. A finger takes it by the dots, because anywhere
 * else it scrolls the page, or picks the card with a tap.
 */
export class Carry {
  /** The id of the carried card, and how far that card is from its place in the deck. */
  id = $state<number>();
  offset = $state.raw<Point>({ x: 0, y: 0 });

  readonly #deck: Deck;
  #hold: Hold | undefined;

  constructor(deck: Deck) {
    this.#deck = deck;
  }

  down = (event: DeckPointerEvent): void => {
    const target = event.target as Element;
    if (this.#hold || event.button !== 0 || target.closest('.controls')) return;
    if (event.pointerType !== 'mouse' && !target.closest('.grip')) return;

    const card = this.#pick(target);
    if (!card) return;
    const deck = event.currentTarget;
    deck.setPointerCapture(event.pointerId);
    const pointer = { x: event.clientX, y: event.clientY };
    const box = card.getBoundingClientRect();
    this.#hold = {
      id: Number(card.dataset.id),
      pointerId: event.pointerId,
      start: pointer,
      pointer,
      at: { x: (pointer.x - box.left) / box.width, y: (pointer.y - box.top) / box.height },
      card,
      deck,
      measures: measure(deck, box.height),
    };
  };

  move = (event: DeckPointerEvent): void => {
    const hold = this.#hold;
    if (event.pointerId !== hold?.pointerId) return;
    hold.pointer = { x: event.clientX, y: event.clientY };
    if (this.id === undefined) {
      const distance = Math.hypot(hold.pointer.x - hold.start.x, hold.pointer.y - hold.start.y);
      if (distance < SLACK) return;
      this.id = hold.id;
      this.#scroll(hold);
    }
    this.#follow(hold);
  };

  up = (event: DeckPointerEvent): void => {
    const hold = this.#hold;
    if (!hold) {
      // The finger came down beside the dots, and the browser did not scroll with it.
      const target = event.target as Element;
      const tapped = event.type === 'pointerup' && event.pointerType !== 'mouse';
      if (tapped && !target.closest('.controls')) this.#pick(target);
    } else if (event.pointerId === hold.pointerId) {
      this.#hold = undefined;
      if (this.id === undefined) return;
      this.id = undefined;
      settle(hold.card, this.offset);
      this.#deck.saveOrder(hold.id);
    }
  };

  /** Picks the card at this part of the page. Where there is none, the picked card is put down. */
  #pick(target: Element): HTMLElement | null {
    const card = target.closest<HTMLElement>('[data-id]');
    this.#deck.heldId = card ? Number(card.dataset.id) : undefined;
    return card;
  }

  /** Keeps the card under the pointer and gives it the place that is nearest. */
  #follow({ id, pointer, at, deck, measures }: Hold): void {
    const box = deck.getBoundingClientRect();
    const from = this.#deck.indexOf(id);
    const { index, x, y } = placeUnderPointer(
      this.#deck.links,
      from,
      at,
      { x: pointer.x - box.left, y: pointer.y - box.top },
      measures,
    );
    if (index !== from) this.#deck.place(from, index);
    this.offset = { x, y };
  }

  /** On every frame of the way, scrolls the page when the card is near an edge of the window. */
  #scroll(hold: Hold, before = performance.now()): void {
    requestAnimationFrame((now) => {
      if (hold !== this.#hold) return;
      const above = Math.min(hold.pointer.y - EDGE, 0);
      const below = Math.max(hold.pointer.y - visibleBottom() + EDGE, 0);
      const pull = Math.max(-1, Math.min((above || below) / EDGE, 1));
      if (pull) scrollBy(0, pull * SPEED * Math.max(now - before, 0));
      this.#follow(hold);
      this.#scroll(hold, now);
    });
  }
}

function measure(deck: HTMLElement, rowHeight: number): Measures {
  const style = getComputedStyle(deck);
  const tracks = style.display === 'grid' ? style.gridTemplateColumns.split(' ').length : 1;
  const columns = tracks === 3 || tracks === 2 ? tracks : 1;
  const columnGap = parseFloat(style.columnGap) || 0;
  return {
    columns,
    columnWidth: (deck.clientWidth + columnGap) / columns - columnGap,
    columnGap,
    rowHeight,
    rowGap: parseFloat(style.rowGap) || 0,
    top: parseFloat(style.paddingTop),
  };
}
