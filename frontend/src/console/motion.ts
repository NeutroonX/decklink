import type { AnimationConfig } from 'svelte/animate';
import { cubicOut } from 'svelte/easing';
import type { Point } from '../shared/layout';

const DURATION = 240;

const lessMotion = matchMedia('(prefers-reduced-motion: reduce)');

/** For `animate:`. A card glides from its old place to its new one, unless a pointer carries it. */
export function glide(
  _card: Element,
  { from, to }: { from: DOMRect; to: DOMRect },
  carried: boolean,
): AnimationConfig {
  if (carried || lessMotion.matches) return {};
  const x = from.left - to.left;
  const y = from.top - to.top;
  return {
    duration: DURATION,
    easing: cubicOut,
    css: (_, left) => `transform: translate(${x * left}px, ${y * left}px)`,
  };
}

/** A card that was let go glides the rest of the way to its place. */
export function settle(card: Element, { x, y }: Point): void {
  if (lessMotion.matches) return;
  card.animate(
    { translate: [`${x}px ${y}px`, '0px 0px'] },
    { duration: DURATION, easing: 'cubic-bezier(0.33, 1, 0.68, 1)' },
  );
}

/** What the owner sees of the page ends here. On a phone the bar at the bottom covers the rest. */
export function visibleBottom(): number {
  const bar = document.querySelector<HTMLElement>('.held-bar');
  return innerHeight - (bar?.offsetHeight ?? 0);
}

/** Scrolls just enough to see where a card belongs, even while it is still on its way. */
export function reveal(card: HTMLElement): void {
  const deck = card.offsetParent;
  if (!deck) return;
  const bottom = visibleBottom();
  // In the list the drawing begins above the slot, and in the grid the controls hang below it.
  const margin = bottom / 6;
  const top = deck.getBoundingClientRect().top + card.offsetTop;
  const hiddenBelow = top + card.offsetHeight + margin - bottom;
  scrollBy({
    top: Math.min(top - margin, Math.max(hiddenBelow, 0)),
    behavior: lessMotion.matches ? 'instant' : 'smooth',
  });
}
