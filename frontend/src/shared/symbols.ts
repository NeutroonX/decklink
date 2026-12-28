import { SYMBOLS, type Art, type SymbolName } from './types';

/** From here on the symbols are logos, and their labels are the names of sites. */
const FIRST_LOGO = SYMBOLS.indexOf('x');

const SITES = new Map<string, SymbolName>([
  ['instagram.com', 'camera'],
  ['reddit.com', 'robot'],
  ['goodreads.com', 'book'],
  ['steamcommunity.com', 'game'],
  ['steampowered.com', 'game'],
  ['x.com', 'x'],
  ['twitter.com', 'x'],
  ['threads.com', 'threads'],
  ['threads.net', 'threads'],
  ['bsky.app', 'bluesky'],
  ['mastodon.social', 'mastodon'],
  ['facebook.com', 'facebook'],
  ['linkedin.com', 'linkedin'],
  ['whatsapp.com', 'whatsapp'],
  ['wa.me', 'whatsapp'],
  ['telegram.me', 'telegram'],
  ['t.me', 'telegram'],
  ['discord.com', 'discord'],
  ['discord.gg', 'discord'],
  ['tiktok.com', 'tiktok'],
  ['youtube.com', 'youtube'],
  ['youtu.be', 'youtube'],
  ['twitch.tv', 'twitch'],
  ['spotify.com', 'spotify'],
  ['letterboxd.com', 'letterboxd'],
  ['pinterest.com', 'pinterest'],
  ['substack.com', 'substack'],
  ['medium.com', 'medium'],
  ['github.com', 'github'],
]);

/** The symbol that fits a web address, for the few sites that have an obvious one. */
export function guessSymbol(address: string): SymbolName | undefined {
  const host = /^(?:https?:\/\/)?([^/?#:@]+)/i.exec(address.trim())?.[1] ?? '';
  return SITES.get(host.toLowerCase().split('.').slice(-2).join('.'));
}

/** What the site behind an address is called, when it has a logo here. */
export function siteName(address: string, art: Pick<Art, 'symbols'>): string | undefined {
  const symbol = guessSymbol(address);
  if (!symbol || SYMBOLS.indexOf(symbol) < FIRST_LOGO) return undefined;
  return art.symbols[symbol].label;
}
