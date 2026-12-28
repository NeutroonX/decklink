import { expect, test } from 'bun:test';
import { guessSymbol } from '../src/shared/symbols';

test.each([
  ['https://www.instagram.com/you', 'camera'],
  ['https://old.reddit.com/user/you', 'robot'],
  ['https://www.goodreads.com/you', 'book'],
  ['https://github.com/you', 'code'],
  ['https://www.youtube.com/@you', 'play'],
  ['https://youtu.be/dQw4w9WgXcQ', 'play'],
  ['https://open.spotify.com/user/you', 'music'],
  ['https://letterboxd.com/you', 'film'],
  ['https://steamcommunity.com/id/you', 'game'],
  ['https://store.steampowered.com/', 'game'],
  ['https://www.twitch.tv/you', 'game'],
  ['https://you.substack.com', 'pen'],
  ['https://medium.com/@you', 'pen'],
] as const)('%s gets the %s', (address, symbol) => {
  expect(guessSymbol(address)).toBe(symbol);
});

test.each(['instagram.com/you', '  HTTPS://WWW.Instagram.COM  ', 'http://instagram.com:443?a=b'])(
  'the address may be written as %p',
  (address) => {
    expect(guessSymbol(address)).toBe('camera');
  },
);

test.each([
  '',
  'https://example.com/instagram.com',
  'https://notinstagram.com',
  'https://instagram.com.example.com',
  'mailto:you@instagram.com',
])('%p is no site with a symbol', (address) => {
  expect(guessSymbol(address)).toBeUndefined();
});
