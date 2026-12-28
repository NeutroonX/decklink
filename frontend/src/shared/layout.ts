import { moved } from './order';
import type { Link, Size } from './types';

/** The grid has three columns on a PC and two on a phone. The list is a grid with one. */
export type Columns = 1 | 2 | 3;

type Card = Pick<Link, 'name' | 'size'>;

interface Cell {
  row: number;
  column: number;
  span: number;
}

/** The deck as it is on the screen, in pixels. */
export interface Measures {
  columns: Columns;
  columnWidth: number;
  columnGap: number;
  rowHeight: number;
  rowGap: number;
  /** Where the first row begins. */
  top: number;
}

export interface Point {
  x: number;
  y: number;
}

const SIZES: readonly Size[] = ['small', 'wide', 'full'];
const LONGEST_NARROW_NAME = 13;
/** A card only leaves its place for one that is closer by this many pixels. */
const HOLD = 8;

export function nextSize(size: Size): Size {
  return SIZES[SIZES.indexOf(size) + 1] ?? 'small';
}

/**
 * Which cards take a whole row on a phone: wide and full ones, those with a long name, and the
 * first of an odd number of narrow ones, so that no gap is left. The server has the same rule
 * for the public page.
 */
export function phoneRows(cards: readonly Card[]): boolean[] {
  const rows = cards.map(
    ({ name, size }) => size !== 'small' || [...name].length > LONGEST_NARROW_NAME,
  );
  let narrow = 0;
  for (let index = 0; index <= rows.length; index += 1) {
    if (rows[index] === false) {
      narrow += 1;
    } else {
      if (narrow % 2 === 1) rows[index - narrow] = true;
      narrow = 0;
    }
  }
  return rows;
}

function spans(cards: readonly Card[], columns: Columns): number[] {
  if (columns === 3) return cards.map(({ size }) => SIZES.indexOf(size) + 1);
  if (columns === 2) return phoneRows(cards).map((row) => (row ? 2 : 1));
  return cards.map(() => 1);
}

/** Where the browser puts the cards: from left to right, on a new row when one does not fit. */
export function cells(cards: readonly Card[], columns: Columns): Cell[] {
  let row = 0;
  let column = 0;
  return spans(cards, columns).map((span) => {
    if (column + span > columns) {
      row += 1;
      column = 0;
    }
    const cell = { row, column, span };
    column += span;
    return cell;
  });
}

/** The place for a new link fills what is left of the last row on a PC. */
export function sizeOfPlaceForNew(cards: readonly Card[]): Size {
  const last = cells(cards, 3).at(-1);
  return last && last.column + last.span === 1 ? 'wide' : 'small';
}

const between = (value: number, least: number, most: number) =>
  Math.min(Math.max(value, least), most);

/**
 * Finds the place for a card that is carried: the one where the point it is held at comes closest
 * to the pointer. Its present place counts as a little closer, so that a card does not jump back
 * and forth in a trembling hand.
 *
 * `held` is the point the card is held at, from 0 to 1 across and down, and `pointer` is relative
 * to the deck. `x` and `y` are how far the card then is from its place, without leaving the deck.
 */
export function placeUnderPointer(
  cards: readonly Card[],
  from: number,
  held: Point,
  pointer: Point,
  { columns, columnWidth, columnGap, rowHeight, rowGap, top }: Measures,
): Point & { index: number } {
  const across = columnWidth + columnGap;
  const down = rowHeight + rowGap;
  let place = { index: from, x: 0, y: 0 };
  let closest = Infinity;
  cards.forEach((_, index) => {
    const layout = cells(moved(cards, from, index), columns);
    const cell = layout[index];
    const last = layout.at(-1);
    if (!cell || !last) return;

    const width = cell.span * across - columnGap;
    // In a list a card only moves up and down.
    const x = columns === 1 ? 0 : pointer.x - held.x * width - cell.column * across;
    const y = pointer.y - top - held.y * rowHeight - cell.row * down;
    const distance = Math.hypot(x, y) - (index === from ? HOLD : 0);
    // Of two equal places the later one leaves no gap before the card.
    if (distance > closest) return;

    closest = distance;
    place = {
      index,
      x: between(x, -cell.column * across, (columns - cell.span - cell.column) * across),
      y: between(y, -cell.row * down, (last.row - cell.row) * down),
    };
  });
  return place;
}
