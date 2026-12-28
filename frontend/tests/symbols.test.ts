import { expect, test } from 'bun:test';
import { guessSymbol } from '../src/shared/symbols';

test.each([
  ['https://www.instagram.com/you', 'camera'],
  ['https://old.reddit.com/user/you', 'robot'],
  ['https://www.goodreads.com/you', 'book'],
  ['https://steamcommunity.com/id/you', 'game'],
  ['https://store.steampowered.com/', 'game'],
  ['https://x.com/you', 'x'],
  ['https://twitter.com/you', 'x'],
  ['https://www.threads.com/@you', 'threads'],
  ['https://bsky.app/profile/you', 'bluesky'],
  ['https://mastodon.social/@you', 'mastodon'],
  ['https://www.facebook.com/you', 'facebook'],
  ['https://www.linkedin.com/in/you', 'linkedin'],
  ['https://wa.me/123', 'whatsapp'],
  ['https://t.me/you', 'telegram'],
  ['https://discord.gg/you', 'discord'],
  ['https://www.tiktok.com/@you', 'tiktok'],
  ['https://www.youtube.com/@you', 'youtube'],
  ['https://youtu.be/dQw4w9WgXcQ', 'youtube'],
  ['https://www.twitch.tv/you', 'twitch'],
  ['https://open.spotify.com/user/you', 'spotify'],
  ['https://letterboxd.com/you', 'letterboxd'],
  ['https://www.pinterest.com/you', 'pinterest'],
  ['https://you.substack.com', 'substack'],
  ['https://medium.com/@you', 'medium'],
  ['https://github.com/you', 'github'],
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
