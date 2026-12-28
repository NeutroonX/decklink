import { expect, test } from 'bun:test';
import { cookieValue, settingCookie } from '../src/shared/cookies';

test('a setting is kept for a year and for every page', () => {
  expect(settingCookie('view', 'grid')).toBe('view=grid; Path=/; Max-Age=31536000; SameSite=Lax');
});

test('a cookie is found by its whole name', () => {
  const cookies = 'preview=on; theme=black; view=grid';
  expect(cookieValue(cookies, 'view')).toBe('grid');
  expect(cookieValue(cookies, 'theme')).toBe('black');
  expect(cookieValue(cookies, 'them')).toBeUndefined();
  expect(cookieValue('', 'view')).toBeUndefined();
});
