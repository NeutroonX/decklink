import { expect, test } from 'bun:test';
import { countText, visitsText } from '../src/shared/visits';

test('visits are counted in words', () => {
  expect(visitsText({ clicks: 0, hidden: false })).toBe('No visits yet');
  expect(visitsText({ clicks: 1, hidden: false })).toBe('1 visit');
  expect(visitsText({ clicks: 128, hidden: false })).toBe('128 visits');
  expect(visitsText({ clicks: 12804, hidden: false })).toBe('12,804 visits');
});

test('a hidden card only says that it is hidden', () => {
  expect(visitsText({ clicks: 128, hidden: true })).toBe('Hidden');
});

test('visits to the page say how many people they were', () => {
  expect(countText({ visits: 0, people: 0 })).toBe('no visits yet');
  expect(countText({ visits: 1, people: 1 })).toBe('1 visit by 1 person');
  expect(countText({ visits: 3, people: 1 })).toBe('3 visits by 1 person');
  expect(countText({ visits: 12804, people: 3100 })).toBe('12,804 visits by 3,100 people');
});
