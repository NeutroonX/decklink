import type { Page } from '@playwright/test';
import { hold, press } from '../support/console-page';
import { emptyDeck, readDeck } from '../support/deck';
import { card, cards } from '../support/deck-page';
import { expect, ownerTest as test } from '../support/fixtures';
import { pick } from '../support/pointer';

/** Goes from the arrange screen to the form of one card, as the owner does. */
async function edit(page: Page, name: string): Promise<void> {
  await page.goto('/console');
  await hold(page, name);
  await pick(page.getByRole('link', { name: `Edit ${name}` }));
  await expect(page.getByRole('heading', { name: 'Edit link' })).toBeVisible();
}

test('adds a link to the end of the deck', async ({ page, owner }) => {
  await page.goto('/console');
  const place = page.getByRole('link', { name: 'Add a link' });
  await pick(place.locator('svg').last()); // the dashed card

  await page.getByLabel('Name').fill('Letterboxd');
  await page.getByLabel('Address').fill('letterboxd.com/you');
  await page.getByLabel('Small text').fill('Films');
  await expect(page.getByRole('radio', { name: 'Letterboxd' })).toBeChecked();
  await pick(page.getByRole('radio', { name: 'Writing' }));
  await press(page, 'Add to deck');
  await expect(page).toHaveURL('/console');

  expect((await readDeck(owner)).at(-1)).toMatchObject({
    name: 'Letterboxd',
    url: 'https://letterboxd.com/you',
    label: 'Films',
    symbol: 'pen',
    size: 'small',
    hidden: false,
  });
  await page.goto('/');
  await expect(cards(page)).toHaveText([/Instagram/, /Reddit/, /Goodreads/, /Letterboxd.*Films/s]);
  await expect(card(page, 'Letterboxd')).toHaveAttribute('href', '/go/letterboxd');
});

test('changes a link and keeps its address on this site', async ({ page }) => {
  await edit(page, 'Reddit');
  await expect(page.getByLabel('Address')).toHaveValue('https://www.reddit.com/');
  await page.getByLabel('Name').fill('Forum');
  await page.getByLabel('Small text').fill('Talk');
  await press(page, 'Save');
  await expect(page).toHaveURL('/console');

  await page.goto('/');
  await expect(cards(page)).toHaveText([/Instagram/, /Forum.*Talk/s, /Goodreads/]);
  await expect(card(page, 'Forum')).toHaveAttribute('href', '/go/reddit');
});

test('drops the changes on Cancel', async ({ page }) => {
  await edit(page, 'Reddit');
  await page.getByLabel('Name').fill('Forum');
  await pick(page.getByRole('link', { name: 'Cancel' }));
  await expect(page).toHaveURL('/console');
  await expect(page.getByRole('main').getByText('Reddit', { exact: true })).toBeVisible();
});

test('hides a card and shows it again', async ({ page }) => {
  await edit(page, 'Reddit');
  await press(page, 'Hide');
  await expect(page).toHaveURL('/console');
  await expect(page.getByText('Hidden', { exact: true })).toBeVisible();
  await page.goto('/');
  await expect(cards(page)).toHaveText([/Instagram/, /Goodreads/]);
  expect((await page.goto('/go/reddit'))?.status()).toBe(404);

  // Hide and Show save the rest of the form as well.
  await edit(page, 'Reddit');
  await page.getByLabel('Small text').fill('Talk');
  await press(page, 'Show');
  await expect(page).toHaveURL('/console');
  await page.goto('/');
  await expect(cards(page)).toHaveText([/Instagram/, /Reddit.*Talk/s, /Goodreads/]);
});

test('asks once more before it removes a card', async ({ page }) => {
  await edit(page, 'Reddit');
  await press(page, 'Remove');
  await press(page, 'Keep it');
  await press(page, 'Remove');
  await press(page, 'Remove for good');
  await expect(page).toHaveURL('/console');

  await page.goto('/');
  await expect(cards(page)).toHaveText([/Instagram/, /Goodreads/]);
});

test('says what is wrong with a name or an address', async ({ page }) => {
  await edit(page, 'Reddit');
  const name = page.getByLabel('Name');
  const address = page.getByLabel('Address');
  await name.fill('');
  await address.fill('javascript:alert(1)');
  await press(page, 'Save');

  await expect(address).toHaveAttribute('aria-invalid', 'true');
  await expect(address).toHaveAccessibleDescription('Use a web address, like https://example.com.');
  await expect(name).toHaveAttribute('aria-invalid', 'true');
  await expect(name).toHaveAccessibleDescription('Give the link a name.');
  await expect(name).toBeFocused();

  await page.goto('/');
  await expect(cards(page)).toHaveText([/Instagram/, /Reddit/, /Goodreads/]);
});

test('keeps what was typed when saving fails, and saves it the next time', async ({ page }) => {
  await edit(page, 'Reddit');
  await page.getByLabel('Name').fill('Forum');
  await page.route('**/console/api/**', (route) => route.abort());
  await press(page, 'Save');
  await expect(page.getByRole('alert')).toHaveText('That did not work. Try again in a moment.');

  await page.unroute('**/console/api/**');
  await press(page, 'Save');
  await expect(page).toHaveURL('/console');
  await expect(page.getByRole('main').getByText('Forum', { exact: true })).toBeVisible();
});

test('keeps what was typed when the session has ended', async ({ page }) => {
  await edit(page, 'Reddit');
  await page.getByLabel('Name').fill('Forum');
  const session = await page.context().cookies();
  await page.context().clearCookies();
  await press(page, 'Save');
  await expect(page.getByRole('alert')).toHaveText(
    'You are logged out. Log in from another window, then try again here.',
  );

  await page.context().addCookies(session);
  await press(page, 'Save');
  await expect(page).toHaveURL('/console');
  await expect(page.getByRole('main').getByText('Forum', { exact: true })).toBeVisible();
});

test('nothing pretends to stop a removal that is on its way', async ({ page }) => {
  await edit(page, 'Reddit');
  await press(page, 'Remove');
  let answer = () => {};
  const held = new Promise<void>((resolve) => (answer = resolve));
  await page.route('**/console/api/**', async (route) => {
    await held;
    await route.continue();
  });
  await press(page, 'Remove for good');

  await expect(page.getByRole('button', { name: 'Keep it' })).toBeDisabled();
  await page.keyboard.press('Escape');
  await expect(page.getByRole('button', { name: 'Remove for good' })).toBeVisible();
  await page.getByRole('link', { name: 'Cancel' }).dispatchEvent('click');
  await expect(page).toHaveURL(/edit$/);

  answer();
  await expect(page).toHaveURL('/console');
});

test('says so when the link was removed in another window', async ({ page, owner }) => {
  await edit(page, 'Reddit');
  await emptyDeck(owner);
  await press(page, 'Save');
  await expect(page.getByRole('alert')).toHaveText('This link was removed in another window.');
});

test('the form of a link that does not exist is a dead link', async ({ page }) => {
  const answer = await page.goto('/console/links/0/edit');
  expect(answer?.status()).toBe(404);
  await expect(page.getByText('Signal lost')).toBeVisible();
});
