import { expect, test } from 'bun:test';
import { themeCookie } from '../src/shared/cookies';

test('the theme is kept for a year and for every page', () => {
  expect(themeCookie('black')).toBe('theme=black; Path=/; Max-Age=31536000; SameSite=Lax');
});
