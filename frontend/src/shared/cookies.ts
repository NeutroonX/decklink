import type { Theme } from './types';

const ONE_YEAR = 60 * 60 * 24 * 365;

/** The theme for every page, written the way the server writes it. */
export function themeCookie(theme: Theme): string {
  return `theme=${theme}; Path=/; Max-Age=${ONE_YEAR}; SameSite=Lax`;
}
