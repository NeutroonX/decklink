import type { Count, Link } from './types';

/** The small text under a card's name on the arrange screen. */
export function visitsText({ clicks, hidden }: Pick<Link, 'clicks' | 'hidden'>): string {
  if (hidden) return 'Hidden';
  if (clicks === 0) return 'No visits yet';
  return counted(clicks, 'visit', 'visits');
}

/** How many came to the page, on the arrange screen. */
export function countText({ visits, people }: Count): string {
  if (visits === 0) return 'no visits yet';
  return `${counted(visits, 'visit', 'visits')} by ${counted(people, 'person', 'people')}`;
}

function counted(number: number, one: string, many: string): string {
  return `${number.toLocaleString('en')} ${number === 1 ? one : many}`;
}
