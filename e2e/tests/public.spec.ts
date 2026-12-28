import type { Page } from '@playwright/test';
import { emptyDeck, examples, fillDeck, readDeck, showAs } from '../support/deck';
import { card, cards, drawing, follow, machine, settled, tool } from '../support/deck-page';
import { expect, test } from '../support/fixtures';
import { boxOf, pick } from '../support/pointer';
import { profile } from '../support/server';

const names = examples.map(({ name }) => new RegExp(name));

const RED = 'rgb(225, 6, 0)';
const WHITE = 'rgb(255, 255, 255)';

/** How many rows the cards stand in: one each in the list, fewer in the grid. */
async function rows(page: Page): Promise<number> {
  const tops = await cards(page).evaluateAll((all) =>
    all.map((card) => card.getBoundingClientRect().top),
  );
  return new Set(tops.map(Math.round)).size;
}

test('shows whose deck it is, and the links in their order', async ({ page }) => {
  await page.goto('/');
  await expect(page).toHaveTitle(profile.handle);
  await expect(page.getByRole('heading', { level: 1 })).toHaveText(profile.handle);
  await expect(page.getByText(profile.tagline, { exact: true })).toBeVisible();
  await expect(cards(page)).toHaveText(names);
});

test('every card leads to its site and counts the visit', async ({ page, owner }) => {
  for (const { name, url } of examples) {
    await page.goto('/');
    await follow(page, name);
    await expect(page).toHaveURL(url);
  }
  expect((await readDeck(owner)).map(({ clicks }) => clicks)).toEqual([1, 1, 1]);
});

test('a look ahead by a browser or a link checker is no visit', async ({ request, owner }) => {
  // Nothing follows the redirect here, because it leads to another site.
  const early = { headers: { 'Sec-Purpose': 'prefetch' }, maxRedirects: 0 };
  expect((await request.get('/go/reddit', early)).status()).toBe(302);
  expect((await request.head('/go/reddit', { maxRedirects: 0 })).status()).toBe(302);
  expect((await readDeck(owner)).map(({ clicks }) => clicks)).toEqual([0, 0, 0]);
});

test.describe('with movement', () => {
  test.use({ reducedMotion: 'no-preference' });

  test('a card leads to its site once the deck has opened', async ({ page }) => {
    await page.goto('/');
    await settled(page);
    await follow(page, 'Instagram');
    await expect(page).toHaveURL('https://www.instagram.com/');
  });
});

test('one card lights up at a time, under the mouse or with the focus', async ({
  page,
  isMobile,
}) => {
  test.skip(isMobile, 'nothing hovers over a phone');
  const instagram = page.getByText('Instagram', { exact: true });
  const reddit = page.getByText('Reddit', { exact: true });
  await page.goto('/');
  await page.keyboard.press('ArrowDown');
  await expect(instagram).toHaveCSS('color', RED);
  await expect(reddit).not.toHaveCSS('color', RED);

  await drawing(page, 'Reddit').hover();
  await expect(reddit).toHaveCSS('color', RED);
  await expect(instagram).not.toHaveCSS('color', RED);
});

test('shows the view the owner picked, whatever a visitor asks for', async ({ page, owner }) => {
  await page.goto('/?view=grid');
  expect(await rows(page)).toBe(3);

  await showAs(owner, 'grid');
  await page.goto('/?view=list');
  expect(await rows(page)).toBeLessThan(3);
  await expect(page.getByRole('link', { name: /list|grid/i })).toHaveCount(0);
});

test('shows the badge, the intro and the note of the owner', async ({ page, owner }) => {
  const [label = '', text = ''] = profile.note.split(' // ');
  for (const view of ['list', 'grid'] as const) {
    await showAs(owner, view);
    await page.goto('/');
    await expect(page.getByRole('heading', { name: profile.intro_title })).toBeVisible();
    await expect(page.getByText(profile.intro_text, { exact: true })).toBeVisible();
    await expect(page.getByRole('img', { name: profile.badge })).toBeVisible();
    const note = page.getByRole('contentinfo');
    await expect(note.getByRole('img', { name: label })).toBeVisible();
    await expect(note).toContainText(`// ${text}`);
  }
});

test('the name of the machine turns red under the pointer and after a click', async ({
  page,
  owner,
  isMobile,
}) => {
  for (const [view, color] of [
    ['list', 'stroke'],
    ['grid', 'color'],
  ] as const) {
    await showAs(owner, view);
    await page.goto('/');
    const name = machine(page);
    await expect(name).toHaveCSS(color, WHITE);

    // The middle of the name may be between two letters. The base around them counts as well.
    const { x, y, width, height } = await boxOf(name);
    const middle = [x + width / 2, y + height / 2] as const;
    if (!isMobile) {
      await page.mouse.move(...middle);
      await expect(name).toHaveCSS(color, RED);
    }
    for (const after of [RED, WHITE]) {
      if (isMobile) await page.touchscreen.tap(...middle);
      else await page.mouse.click(...middle);
      await page.mouse.move(0, 0);
      await expect(name).toHaveCSS(color, after);
    }
  }
});

test('switches to black and remembers it', async ({ page }) => {
  const background = page.locator('html');
  await page.goto('/');
  await expect(background).toHaveCSS('background-color', 'rgb(255, 255, 255)');

  await pick(tool(page, 'Switch to black'));
  await expect(background).toHaveCSS('background-color', 'rgb(0, 0, 0)');

  await page.goto('/');
  await expect(background).toHaveCSS('background-color', 'rgb(0, 0, 0)');

  await pick(tool(page, 'Switch to white'));
  await expect(background).toHaveCSS('background-color', 'rgb(255, 255, 255)');
});

test('arrow keys pick a card and Enter opens it', async ({ page }) => {
  await page.goto('/');
  await page.keyboard.press('ArrowDown');
  await expect(card(page, 'Instagram')).toBeFocused();
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('ArrowDown');
  await expect(card(page, 'Goodreads')).toBeFocused();
  await page.keyboard.press('ArrowUp');
  await expect(card(page, 'Reddit')).toBeFocused();

  await page.keyboard.press('Enter');
  await expect(page).toHaveURL('https://www.reddit.com/');
});

test('arrow keys work in the grid too', async ({ page, owner, isMobile }) => {
  await fillDeck(owner);
  await showAs(owner, 'grid');
  await page.goto('/');
  await page.keyboard.press('ArrowRight');
  await page.keyboard.press('ArrowRight');
  await expect(card(page, 'Reddit')).toBeFocused();
  await page.keyboard.press('ArrowLeft');
  await expect(card(page, 'Instagram')).toBeFocused();

  // The last card stands in the last column. That column has other cards on a phone.
  const [twoAbove, above, top] = isMobile
    ? ['My film', 'My pen', 'Instagram']
    : ['My play', 'My game', 'Goodreads'];
  await page.keyboard.press('End');
  await expect(card(page, 'My chat')).toBeFocused();
  await page.keyboard.press('ArrowUp');
  await expect(card(page, above)).toBeFocused();
  await page.keyboard.press('ArrowUp');
  await expect(card(page, twoAbove)).toBeFocused();
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('ArrowDown');
  await expect(card(page, 'My chat')).toBeFocused();
  await page.keyboard.press('ArrowDown');
  await expect(card(page, top)).toBeFocused();
});

test('a deck of twelve keeps its order, and every name and card can be picked', async ({
  page,
  owner,
}) => {
  const all = await fillDeck(owner);
  for (const [view, part] of [
    ['list', drawing],
    ['grid', card],
  ] as const) {
    await showAs(owner, view);
    await page.goto('/');
    await expect(cards(page)).toHaveText(all.map((name) => new RegExp(name)));
    for (const name of all) {
      await pick(part(page, name), { trial: true });
      await pick(card(page, name).getByText(name, { exact: true }), { trial: true });
    }
  }
});

test('a deck without links says so', async ({ page, owner }) => {
  await emptyDeck(owner);
  for (const view of ['list', 'grid'] as const) {
    await showAs(owner, view);
    await page.goto('/');
    await expect(page.getByText('No links yet')).toBeVisible();
    await page.keyboard.press('ArrowDown');
  }
});

test.describe('without JavaScript', () => {
  test.use({ javaScriptEnabled: false });

  test('the deck, its switch and its links work', async ({ page }) => {
    await page.goto('/');
    await expect(cards(page)).toHaveText(names);

    await pick(tool(page, 'Switch to black'));
    await expect(page.locator('html')).toHaveCSS('background-color', 'rgb(0, 0, 0)');

    await pick(card(page, 'Reddit'));
    await expect(page).toHaveURL('https://www.reddit.com/');
  });
});

for (const lost of ['/nothing-here', '/go/nothing-here']) {
  test(`${lost} says "Signal lost" and shows the way back`, async ({ page }) => {
    const answer = await page.goto(lost);
    expect(answer?.status()).toBe(404);
    await expect(page.getByText('Signal lost')).toBeVisible();
    await expect(page.getByText('No such link')).toBeVisible();

    await pick(page.getByRole('link', { name: 'See all links' }));
    await expect(cards(page)).toHaveText(names);
  });
}
