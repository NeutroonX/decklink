/**
 * Moves the hero cards. The line of the shown card fills up in CSS, and when it is full the next card
 * comes. So everything that stops the line stops the cards too, and with less motion asked for they
 * only move by hand.
 */
export function runHero(hero: HTMLElement): void {
  const track = hero.querySelector<HTMLElement>('.hero-track');
  const controls = hero.querySelector<HTMLElement>('.hero-controls');
  const pause = hero.querySelector<HTMLElement>('.hero-pause');
  if (!track || !controls || !pause) return;
  const cards = [...track.children] as HTMLElement[];
  const places = [...controls.querySelectorAll('.hero-place')];
  let shown = 0;

  const mark = (index: number) => {
    shown = index;
    places.forEach((place, at) => {
      if (at === index) place.setAttribute('aria-current', 'true');
      else place.removeAttribute('aria-current');
    });
  };

  /** How far the track is scrolled when a card is in place. The last ones share the far end. */
  const offsetOf = (card: HTMLElement) =>
    Math.min(card.offsetLeft - (cards[0]?.offsetLeft ?? 0), track.scrollWidth - track.clientWidth);

  const show = (index: number) => {
    const card = cards[index];
    if (!card) return;
    mark(index);
    track.scrollTo({ left: offsetOf(card) });
  };

  places.forEach((place, index) => {
    place.addEventListener('click', () => show(index));
    place.addEventListener('animationend', () => show((index + 1) % cards.length));
  });

  pause.addEventListener('click', () => {
    const paused = hero.classList.toggle('paused');
    pause.ariaPressed = String(paused);
  });

  // The Tab key reaches a card that only looks in from the side. A mouse button does as well, but
  // then the card must stay where it is, or the click would miss it.
  cards.forEach((card, index) => {
    card.addEventListener('focusin', () => {
      if (card.querySelector(':focus-visible')) show(index);
    });
  });

  // Scrolled by hand: the nearest card is the shown one.
  track.addEventListener('scrollend', () => {
    const distance = (card: HTMLElement) => Math.abs(offsetOf(card) - track.scrollLeft);
    const nearest = cards.reduce((best, card) => (distance(card) < distance(best) ? card : best));
    const index = cards.indexOf(nearest);
    if (index !== shown) mark(index);
  });

  const touched = (isTouched: boolean) => () => hero.classList.toggle('touched', isTouched);
  track.addEventListener('touchstart', touched(true), { passive: true });
  track.addEventListener('touchend', touched(false));
  track.addEventListener('touchcancel', touched(false));

  mark(0);
  controls.hidden = false;
}
