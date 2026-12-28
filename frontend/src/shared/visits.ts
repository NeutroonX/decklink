import type { Link } from './types';

/** The small text under a card's name on the arrange screen. */
export function visitsText({ clicks, hidden }: Pick<Link, 'clicks' | 'hidden'>): string {
  if (hidden) return 'Hidden';
  if (clicks === 0) return 'No visits yet';
  return clicks === 1 ? '1 visit' : `${clicks.toLocaleString('en')} visits`;
}
