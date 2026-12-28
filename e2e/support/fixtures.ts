import {
  expect,
  test as base,
  type APIRequestContext,
  type BrowserContext,
  type Page,
} from '@playwright/test';
import { resetDeck } from './deck';
import { address, password } from './server';

type Session = Awaited<ReturnType<BrowserContext['storageState']>>;

/**
 * Makes every other site an empty page. A card leads there with a redirect, whose target Playwright
 * cannot replace, so this goes through Chromium's own protocol.
 */
async function standInForOtherSites(page: Page): Promise<void> {
  const chromium = await page.context().newCDPSession(page);
  chromium.on('Fetch.requestPaused', ({ requestId }) =>
    chromium.send('Fetch.fulfillRequest', { requestId, responseCode: 200 }),
  );
  await chromium.send('Fetch.enable', { patterns: [{ urlPattern: 'https://*' }] });
}

/** Every test starts with the three example links and a browser that was never here. */
export const test = base.extend<{ owner: APIRequestContext }, { session: Session }>({
  // One login for all tests: checking a password is slow on purpose.
  session: [
    async ({ playwright }, use) => {
      const api = await playwright.request.newContext({ baseURL: address });
      const answer = await api.post('/console/login', { form: { password } });
      expect(answer.url()).toBe(`${address}/console`);
      await use(await api.storageState());
      await api.dispose();
    },
    { scope: 'worker' },
  ],

  // The owner's side of the server, for what a test needs but is not about.
  owner: [
    async ({ playwright, session }, use) => {
      const api = await playwright.request.newContext({ baseURL: address, storageState: session });
      await resetDeck(api);
      await use(api);
      await api.dispose();
    },
    { auto: true },
  ],

  // An error in the browser fails any test, whatever it is about.
  page: async ({ page }, use) => {
    const errors: string[] = [];
    page.on('pageerror', (error) => errors.push(error.message));
    page.on('console', (message) => {
      // Requests may fail, some tests are about that.
      const isRequest = message.text().startsWith('Failed to load resource');
      if (message.type() === 'error' && !isRequest) errors.push(message.text());
    });
    await standInForOtherSites(page);
    await use(page);
    expect(errors, 'errors in the browser').toEqual([]);
  },
});

/** The same, but the owner is logged in. */
export const ownerTest = test.extend({
  storageState: ({ session }, use) => use(session),
});

export { expect };
