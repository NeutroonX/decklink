import type { Page } from '@playwright/test';
import { addLink, longest, readDeck, showAs } from '../support/deck';
import { cards } from '../support/deck-page';
import { expect, ownerTest, test } from '../support/fixtures';
import { address, profile } from '../support/server';

/** Opens pages, and finds nothing missing on them and nothing asked of other sites. */
async function expectQuiet(page: Page, screens: string[]): Promise<void> {
  const problems: string[] = [];
  page.on('response', (answer) => {
    if (answer.status() >= 400) problems.push(`${answer.status()} for ${answer.url()}`);
  });
  page.on('request', (request) => {
    if (!request.url().startsWith(address)) problems.push(`a request to ${request.url()}`);
  });
  for (const screen of screens) {
    await page.goto(screen);
    await page.evaluate(() => document.fonts.ready);
  }
  expect(problems).toEqual([]);
}

test('the pages for visitors load only files of this site', async ({ page, owner }) => {
  await expectQuiet(page, ['/', '/?theme=black', '/console/login']);
  await showAs(owner, 'grid');
  await expectQuiet(page, ['/']);
});

ownerTest('the pages for the owner load only files of this site', async ({ page, owner }) => {
  const [link] = await readDeck(owner);
  await expectQuiet(page, ['/console', '/console/links/new', `/console/links/${link?.id}/edit`]);
  await showAs(owner, 'grid');
  await expectQuiet(page, ['/console']);
});

test('the icons and the picture for sharing exist', async ({ page }) => {
  await page.goto('/');
  const files = await page
    .locator('link[rel="icon"], link[rel="apple-touch-icon"], meta[property="og:image"]')
    .evaluateAll((all) =>
      all.map((one) => one.getAttribute('href') ?? one.getAttribute('content')),
    );
  expect(files).toHaveLength(3);
  for (const file of files) {
    expect.soft((await page.request.get(String(file))).status(), `status of ${file}`).toBe(200);
  }
});

test('allows only its own files, and no other site to frame it', async ({ request }) => {
  const headers = (await request.get('/')).headers();
  const policy = headers['content-security-policy']?.split('; ');
  expect(policy).toEqual(
    expect.arrayContaining([
      "default-src 'none'",
      "script-src 'self'",
      "form-action 'self'",
      "frame-ancestors 'none'",
    ]),
  );
  expect(headers['x-content-type-options']).toBe('nosniff');
  expect(headers['referrer-policy']).toBe('strict-origin-when-cross-origin');
  expect(headers['strict-transport-security']).toBeTruthy();
});

test('keeps the session from scripts, from other sites and from plain http', ({ session }) => {
  expect(session.cookies).toEqual([
    expect.objectContaining({ httpOnly: true, sameSite: 'Lax', secure: true }),
  ]);
});

test('a stranger cannot use the API', async ({ request, owner }) => {
  const deck = await readDeck(owner);
  const ids = deck.map(({ id }) => id);
  for (const attempt of [
    request.post('/console/api/links', { data: longest }),
    request.patch(`/console/api/links/${ids[0]}`, { data: { hidden: true } }),
    request.delete(`/console/api/links/${ids[0]}`),
    request.put('/console/api/links/order', { data: { ids: ids.toReversed() } }),
  ]) {
    const answer = await attempt;
    expect(answer.status()).toBe(401);
    expect(await answer.json()).toEqual({ error: 'signed_out' });
  }
  expect(await readDeck(owner)).toEqual(deck);
});

test('another site cannot use the session of the owner', async ({ owner }) => {
  const deck = await readDeck(owner);
  const answer = await owner.delete(`/console/api/links/${deck[0]?.id}`, {
    headers: { 'Sec-Fetch-Site': 'cross-site' },
  });
  expect(answer.status()).toBe(403);
  expect(await readDeck(owner)).toEqual(deck);
});

ownerTest('shows markup in a name or a small text as it was typed', async ({ page, owner }) => {
  const name = `</script><b>"A" & 'B'`;
  const label = '<i>&amp;</i>';
  const { id } = await addLink(owner, { ...longest, name, label });

  for (const view of ['list', 'grid'] as const) {
    await showAs(owner, view);
    await page.goto('/');
    await expect(cards(page).last()).toContainText(name);
    await expect(cards(page).last()).toHaveAccessibleName(`${name}, ${label}`);
  }

  await page.goto('/console');
  await expect(page.getByRole('main').getByText(name, { exact: true })).toBeVisible();

  await page.goto(`/console/links/${id}/edit`);
  await expect(page).toHaveTitle(`Edit ${name} - ${profile.handle}`);
  await expect(page.getByLabel('Name')).toHaveValue(name);
  await expect(page.getByLabel('Small text')).toHaveValue(label);
});
