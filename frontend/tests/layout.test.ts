import { describe, expect, test } from 'bun:test';
import {
  cells,
  nextSize,
  phoneRows,
  placeUnderPointer,
  sizeOfPlaceForNew,
  type Columns,
  type Measures,
} from '../src/shared/layout';
import { moved } from '../src/shared/order';
import type { Size } from '../src/shared/types';

const card = (name: string, size: Size = 'small') => ({ name, size });
const sizes = (...list: Size[]) => list.map((size, index) => card(`Card ${index}`, size));

test('the sizes follow each other in a circle', () => {
  expect(nextSize('small')).toBe('wide');
  expect(nextSize('wide')).toBe('full');
  expect(nextSize('full')).toBe('small');
});

// The server has the same rule for the public page. The tests in src/views/deck.rs try the first
// seven of these decks and expect the same answers.
describe('on a phone', () => {
  const decks: [rule: string, cards: ReturnType<typeof card>[], rows: boolean[]][] = [
    ['two small cards share a row', [card('One'), card('Two')], [false, false]],
    ['a lone small card takes a row', [card('One')], [true]],
    [
      'the first of an odd number of small cards takes a row',
      [card('One'), card('Two'), card('Three')],
      [true, false, false],
    ],
    ['a large card takes a row', [card('One', 'wide'), card('Two', 'full')], [true, true]],
    [
      'a name of 13 characters fits half a row',
      [card('Thirteen char'), card('Thirteen char')],
      [false, false],
    ],
    ['a longer name takes a row', [card('Fourteen chars'), card('Fourteen chars')], [true, true]],
    [
      'small cards are counted from one large card to the next',
      [
        card('One'),
        card('Two', 'wide'),
        card('Three'),
        card('Four'),
        card('Five', 'full'),
        card('Six'),
        card('Seven'),
        card('Eight'),
      ],
      [true, true, false, false, true, true, false, false],
    ],
    ['an empty deck has no rows', [], []],
    [
      'a character is counted once, however many bytes it has',
      [card('🎬🎬🎬🎬🎬🎬🎬🎬🎬🎬🎬🎬🎬'), card('Two')],
      [false, false],
    ],
  ];

  test.each(decks)('%s', (_, cards, rows) => {
    expect(phoneRows(cards)).toEqual(rows);
  });
});

describe('cells', () => {
  const places = (cards: ReturnType<typeof card>[], columns: Columns) =>
    cells(cards, columns).map(({ row, column, span }) => [row, column, span]);

  test('a card that does not fit goes to a new row', () => {
    expect(places(sizes('small', 'wide', 'wide', 'small', 'full', 'small'), 3)).toEqual([
      [0, 0, 1],
      [0, 1, 2],
      [1, 0, 2],
      [1, 2, 1],
      [2, 0, 3],
      [3, 0, 1],
    ]);
  });

  test('a phone has two columns', () => {
    expect(places(sizes('wide', 'small', 'small', 'small'), 2)).toEqual([
      [0, 0, 2],
      [1, 0, 2],
      [2, 0, 1],
      [2, 1, 1],
    ]);
  });

  test('a list has one', () => {
    expect(places(sizes('wide', 'full'), 1)).toEqual([
      [0, 0, 1],
      [1, 0, 1],
    ]);
  });
});

test('the place for a new link fills the last row', () => {
  expect(sizeOfPlaceForNew([])).toBe('small');
  expect(sizeOfPlaceForNew(sizes('small'))).toBe('wide');
  expect(sizeOfPlaceForNew(sizes('small', 'small'))).toBe('small');
  expect(sizeOfPlaceForNew(sizes('wide'))).toBe('small');
  expect(sizeOfPlaceForNew(sizes('small', 'small', 'small'))).toBe('small');
  expect(sizeOfPlaceForNew(sizes('wide', 'small', 'small'))).toBe('wide');
  expect(sizeOfPlaceForNew(sizes('small', 'small', 'wide'))).toBe('small');
  expect(sizeOfPlaceForNew(sizes('full'))).toBe('small');
});

describe('a carried card', () => {
  const middle = { x: 0.5, y: 0.5 };
  const list: Measures = {
    columns: 1,
    columnWidth: 1000,
    columnGap: 0,
    rowHeight: 100,
    rowGap: 0,
    top: 50,
  };
  const grid: Measures = {
    columns: 3,
    columnWidth: 100,
    columnGap: 10,
    rowHeight: 100,
    rowGap: 20,
    top: 0,
  };
  const phone: Measures = { ...grid, columns: 2 };

  test('changes places in a list when it is over half of the next one', () => {
    const cards = sizes('small', 'small', 'small');
    const at = (y: number) => placeUnderPointer(cards, 0, middle, { x: 700, y }, list);
    expect(at(100)).toEqual({ index: 0, x: 0, y: 0 });
    expect(at(145)).toEqual({ index: 0, x: 0, y: 45 });
    expect(at(155)).toEqual({ index: 1, x: 0, y: -45 });
    expect(at(290)).toEqual({ index: 2, x: 0, y: -10 });
  });

  test('keeps its place on the border between two', () => {
    const cards = sizes('small', 'small');
    for (const from of [0, 1]) {
      for (const y of [147, 150, 153]) {
        expect(placeUnderPointer(cards, from, middle, { x: 0, y }, list).index).toBe(from);
      }
    }
  });

  test('goes where the pointer is in a grid', () => {
    const cards = sizes('wide', 'small', 'small', 'small');
    const at = (x: number, y: number) => placeUnderPointer(cards, 1, middle, { x, y }, grid);
    expect(at(270, 50)).toEqual({ index: 1, x: 0, y: 0 });
    expect(at(60, 50)).toEqual({ index: 0, x: 10, y: 0 });
    expect(at(50, 165)).toEqual({ index: 2, x: 0, y: -5 });
    expect(at(160, 170)).toEqual({ index: 3, x: 0, y: 0 });
  });

  test('stays inside the deck, however far away the pointer is', () => {
    const cards = sizes('small', 'small', 'small');
    const place = (measures: Measures, x: number, y: number) => {
      const { index, x: right, y: down } = placeUnderPointer(cards, 1, middle, { x, y }, measures);
      return { index, away: Math.hypot(right, down) };
    };
    expect(place(list, 0, -5000)).toEqual({ index: 0, away: 0 });
    expect(place(list, 0, 5000)).toEqual({ index: 2, away: 0 });
    expect(place(grid, -5000, 50)).toEqual({ index: 0, away: 0 });
    expect(place(grid, 5000, 50)).toEqual({ index: 2, away: 0 });
  });

  test('is held at the point where it was picked up', () => {
    const cards = sizes('small', 'small');
    const nearTheTop = { x: 0.5, y: 0.1 };
    expect(placeUnderPointer(cards, 0, nearTheTop, { x: 0, y: 105 }, list).index).toBe(0);
    expect(placeUnderPointer(cards, 0, nearTheTop, { x: 0, y: 115 }, list).index).toBe(1);
  });

  // A card over the whole row is in the second row after one small card, and after two.
  test('leaves no gap where two places look the same', () => {
    const cards = sizes('full', 'small', 'small');
    expect(placeUnderPointer(cards, 0, middle, { x: 160, y: 170 }, grid).index).toBe(2);
  });

  test('changes nothing when it is put back where it was', () => {
    const cards = sizes('small', 'full', 'small');
    expect(placeUnderPointer(cards, 1, middle, { x: 165, y: 175 }, grid).index).toBe(1);
  });

  test.each([
    ['list', list],
    ['grid', grid],
    ['grid on a phone', phone],
  ] as const)('does not jump back and forth in a %s', (_, measures) => {
    const cards = sizes('small', 'wide', 'small', 'small', 'full', 'small', 'small');
    const jumps: object[] = [];
    for (let from = 0; from < cards.length; from += 1) {
      for (let x = 0; x <= 330; x += 15) {
        for (let y = 0; y <= 800; y += 15) {
          const { index: to } = placeUnderPointer(cards, from, middle, { x, y }, measures);
          const deck = moved(cards, from, to);
          const { index: next } = placeUnderPointer(deck, to, middle, { x, y }, measures);
          if (next !== to) jumps.push({ from, x, y, to, next });
        }
      }
    }
    expect(jumps).toEqual([]);
  });
});
