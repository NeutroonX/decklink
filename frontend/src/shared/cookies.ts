const ONE_YEAR = 60 * 60 * 24 * 365;

/** A setting that every page reads, written the way the server writes it. */
export function settingCookie(name: 'view' | 'theme', value: string): string {
  return `${name}=${value}; Path=/; Max-Age=${ONE_YEAR}; SameSite=Lax`;
}

/** The value of one cookie in `document.cookie`. */
export function cookieValue(cookies: string, name: string): string | undefined {
  const start = `${name}=`;
  return cookies
    .split('; ')
    .find((cookie) => cookie.startsWith(start))
    ?.slice(start.length);
}
