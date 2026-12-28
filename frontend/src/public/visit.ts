/**
 * Tells the server that somebody looks at the page. A page that is opened out of sight, in another tab
 * or ahead of time, waits until it is seen.
 */
export function countVisit(): void {
  if (document.visibilityState === 'hidden') {
    document.addEventListener('visibilitychange', countVisit, { once: true });
    return;
  }
  // For the visitor nothing is wrong when it does not arrive.
  fetch('/visit', { method: 'POST', keepalive: true }).catch(() => {});
}
