import type { APIRequestContext } from '@playwright/test';
import { showAs } from '../support/deck';
import { expect, ownerTest, test } from '../support/fixtures';

type Count = { visits: number; people: number };

/** Everybody so far. The other tests open the page too, so only the difference says something. */
async function countAll(owner: APIRequestContext): Promise<Count> {
  const answer = await owner.get('/console/api/visits?since=0');
  return ((await answer.json()) as { all: Count }).all;
}

test('counts a person once, however often they load the page', async ({ page, owner }) => {
  const before = await countAll(owner);
  for (const view of ['list', 'grid'] as const) {
    await showAs(owner, view);
    const counted = page.waitForResponse('/visit');
    await page.goto('/');
    expect((await counted).status()).toBe(204);
  }
  expect(await countAll(owner)).toEqual({ visits: before.visits + 1, people: before.people + 1 });
});

test('counts somebody else as another person', async ({ page, browser, owner }) => {
  const before = await countAll(owner);
  const other = await browser.newPage();
  for (const visitor of [page, other]) {
    const counted = visitor.waitForResponse('/visit');
    await visitor.goto('/');
    await counted;
  }
  await other.close();
  expect(await countAll(owner)).toEqual({ visits: before.visits + 2, people: before.people + 2 });
});

test('the login page and a dead link are no visit', async ({ page }) => {
  const asked: string[] = [];
  page.on('request', (request) => asked.push(new URL(request.url()).pathname));
  for (const address of ['/console/login', '/nothing-here']) {
    await page.goto(address, { waitUntil: 'networkidle' });
  }
  expect(asked).not.toContain('/visit');
});

ownerTest('the owner is not counted and sees how many came', async ({ page, owner }) => {
  const before = await countAll(owner);
  const answered = page.waitForResponse('/visit');
  await page.goto('/');
  await answered;
  expect(await countAll(owner)).toEqual(before);

  await page.route('**/console/api/visits?*', (route) =>
    route.fulfill({
      json: { today: { visits: 12, people: 8 }, all: { visits: 1340, people: 1 } },
    }),
  );
  await page.goto('/console');
  await expect(page.getByText('Today 12 visits by 8 people')).toBeVisible();
  await expect(page.getByText('All time 1,340 visits by 1 person')).toBeVisible();
});

ownerTest('the deck can be arranged when the count does not load', async ({ page }) => {
  await page.route('**/console/api/visits?*', (route) => route.fulfill({ status: 500 }));
  await page.goto('/console');
  await expect(page.getByText('The visits could not be loaded.')).toBeVisible();
  await expect(page.getByRole('button', { name: 'Move Reddit' })).toBeVisible();
});
