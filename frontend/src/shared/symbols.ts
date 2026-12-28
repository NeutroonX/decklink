import type { SymbolName } from './types';

const SITES = new Map<string, SymbolName>([
  ['instagram.com', 'camera'],
  ['reddit.com', 'robot'],
  ['goodreads.com', 'book'],
  ['github.com', 'code'],
  ['youtube.com', 'play'],
  ['youtu.be', 'play'],
  ['spotify.com', 'music'],
  ['letterboxd.com', 'film'],
  ['steamcommunity.com', 'game'],
  ['steampowered.com', 'game'],
  ['twitch.tv', 'game'],
  ['substack.com', 'pen'],
  ['medium.com', 'pen'],
]);

/** The symbol that fits a web address, for the few sites that have an obvious one. */
export function guessSymbol(address: string): SymbolName | undefined {
  const host = /^(?:https?:\/\/)?([^/?#:@]+)/i.exec(address.trim())?.[1] ?? '';
  return SITES.get(host.toLowerCase().split('.').slice(-2).join('.'));
}
