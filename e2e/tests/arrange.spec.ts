import type { Page } from '@playwright/test';
import { expectArranged, grip, hold, press, showGrid, stored } from '../support/console-page';
import { addLink, emptyDeck, fillDeck, longest, showAs } from '../support/deck';
import { card, cards, follow, tool } from '../support/deck-page';
import { expect, ownerTest as test } from '../support/fixtures';
import { boxOf, carry, drag, pick } from '../support/pointer';

/** The order holds on the screen, after a reload and for visitors. */
async function expectOrder(page: Page, names: string[]): Promise<void> {
  await expectArranged(page, names);
  await page.reload();
  await expectArranged(page, names);
  await pick(page.getByRole('link', { name: 'Done' }));
  await expect(page).toHaveURL('/');
  await expect(cards(page)).toHaveText(names.map((name) => new RegExp(name)));
}

const expectBlack = (page: Page): Promise<void> =>
  expect(page.locator('html')).toHaveCSS('background-color', 'rgb(0, 0, 0)');

/** How wide a card is for visitors, who see the grid. */
async function publicWidth(page: Page, name: string): Promise<number> {
  await page.goto('/');
  return (await boxOf(card(page, name))).width;
}

test.beforeEach(async ({ page }) => {
  await page.goto('/console');
  await expectArranged(page, ['Instagram', 'Reddit', 'Goodreads']);
});

test('drags a card by its dots', async ({ page }) => {
  await stored(page, () => drag(grip(page, 'Goodreads'), grip(page, 'Instagram')));
  await expectOrder(page, ['Goodreads', 'Instagram', 'Reddit']);
});

test('drags a card into the next column of the grid', async ({ page }) => {
  await showGrid(page);
  await stored(page, () => drag(grip(page, 'Reddit'), grip(page, 'Goodreads')));
  await expectOrder(page, ['Instagram', 'Goodreads', 'Reddit']);
});

test('drags a card past the edge of the window', async ({ page, owner }) => {
  const names = await fillDeck(owner);
  await page.reload();
  await expectArranged(page, names);

  const last = grip(page, 'My chat');
  await last.scrollIntoViewIfNeeded();
  const scrolledToTheTop = () => page.waitForFunction(() => scrollY === 0);
  await stored(page, () => carry(last, { x: 100, y: 10 }, scrolledToTheTop));
  await expectOrder(page, ['My chat', ...names.slice(0, -1)]);
});

test('moves a card earlier and later with the buttons', async ({ page }) => {
  await hold(page, 'Reddit');
  await stored(page, () => press(page, 'Move Reddit earlier'));
  await expectArranged(page, ['Reddit', 'Instagram', 'Goodreads']);

  await stored(page, () => press(page, 'Move Reddit later'));
  await stored(page, () => press(page, 'Move Reddit later'));
  await expectOrder(page, ['Instagram', 'Goodreads', 'Reddit']);
});

test('moves a card with the arrow keys on its dots', async ({ page }) => {
  await grip(page, 'Instagram').focus();
  await stored(page, () => page.keyboard.press('ArrowDown'));
  await expectArranged(page, ['Reddit', 'Instagram', 'Goodreads']);
  await expect(grip(page, 'Instagram')).toBeFocused();

  await stored(page, () => page.keyboard.press('ArrowDown'));
  await stored(page, () => page.keyboard.press('ArrowUp'));
  await expectOrder(page, ['Reddit', 'Instagram', 'Goodreads']);
});

test('gives a card another width', async ({ page, owner }) => {
  await showAs(owner, 'grid');
  const before = await publicWidth(page, 'Reddit');

  await page.goto('/console');
  await hold(page, 'Reddit');
  const width = page.getByRole('button', { name: 'change width of Reddit' });
  await expect(width).toHaveText('Small');
  await stored(page, () => pick(width));
  await expect(width).toHaveText('Wide');

  await page.reload();
  await hold(page, 'Reddit');
  await expect(width).toHaveText('Wide');

  // Two of the three columns on a PC, and both columns on a phone.
  expect(await publicWidth(page, 'Reddit')).toBeGreaterThan(before * 2);
});

test('shows how often a card was followed', async ({ page }) => {
  await expect(page.getByText('No visits yet')).toHaveCount(3);
  await page.goto('/');
  await follow(page, 'Reddit');
  await expect(page).toHaveURL('https://www.reddit.com/');
  await page.goto('/console');
  await expect(page.getByText('1 visit', { exact: true })).toBeVisible();
  await expect(page.getByText('No visits yet')).toHaveCount(2);
});

test('shares the theme with the public page', async ({ page }) => {
  await page.goto('/');
  await pick(tool(page, 'Switch to black'));
  await expectBlack(page);
  await page.goto('/console');
  await expectBlack(page);
});

test('decides how visitors see the deck', async ({ page }) => {
  await stored(page, () => showGrid(page));
  await page.reload();
  await expect(page.getByRole('button', { name: 'Grid view' })).toHaveAttribute(
    'aria-pressed',
    'true',
  );
  await page.context().clearCookies();
  await page.goto('/');
  await expect(page.locator('main')).toHaveClass('grid');
});

test('switches the theme on the arrange screen', async ({ page, isMobile }) => {
  test.skip(isMobile, 'a phone has no room for this switch');
  await press(page, 'Switch to black');
  await expectBlack(page);
  await page.goto('/');
  await expectBlack(page);
});

test('starts an empty deck with the place for a new link', async ({ page, owner }) => {
  await emptyDeck(owner);
  for (const view of ['list', 'grid'] as const) {
    await showAs(owner, view);
    await page.goto('/console');
    await expect(page.getByRole('link', { name: 'Add a link' })).toBeVisible();
    await expectArranged(page, []);
  }
});

test('saves a change before "Done" leaves the page', async ({ page }) => {
  // The change is still on its way to the server when "Done" is pressed.
  await page.route('**/console/api/**', async (route) => {
    await page.getByText('Saving', { exact: true }).waitFor();
    await route.continue();
  });
  await hold(page, 'Reddit');
  await press(page, 'Move Reddit earlier');
  await pick(page.getByRole('link', { name: 'Done' }));
  await expect(page).toHaveURL('/');
  await expect(cards(page)).toHaveText([/Reddit/, /Instagram/, /Goodreads/]);
});

test('puts a card back when the change cannot be saved', async ({ page }) => {
  await page.route('**/console/api/**', (route) => route.abort());
  await hold(page, 'Reddit');
  await press(page, 'Move Reddit earlier');
  await expect(page.getByRole('alert')).toHaveText(
    'That did not save, so the deck is back as it was.',
  );
  await expectArranged(page, ['Instagram', 'Reddit', 'Goodreads']);
});

test('loads the deck again when it was changed in another window', async ({ page, owner }) => {
  await addLink(owner, longest);
  await hold(page, 'Reddit');
  await press(page, 'Move Reddit earlier');
  await expect(page.getByRole('alert')).toHaveText(
    'The deck was changed in another window, so it was loaded again.',
  );
  await expectArranged(page, ['Instagram', 'Reddit', 'Goodreads', longest.name]);
});

test('asks for the password when the session has ended', async ({ page }) => {
  await page.context().clearCookies();
  await hold(page, 'Reddit');
  await press(page, 'Move Reddit earlier');
  await expect(page).toHaveURL('/console/login');
});
