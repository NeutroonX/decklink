import { expect, test } from 'bun:test';
import { visitsText } from '../src/shared/visits';

test('visits are counted in words', () => {
  expect(visitsText({ clicks: 0, hidden: false })).toBe('No visits yet');
  expect(visitsText({ clicks: 1, hidden: false })).toBe('1 visit');
  expect(visitsText({ clicks: 128, hidden: false })).toBe('128 visits');
  expect(visitsText({ clicks: 12804, hidden: false })).toBe('12,804 visits');
});

test('a hidden card only says that it is hidden', () => {
  expect(visitsText({ clicks: 128, hidden: true })).toBe('Hidden');
});
