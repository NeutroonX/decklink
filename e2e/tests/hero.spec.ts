import type { Page } from '@playwright/test';
import { longestHero, showHero, type HeroCard } from '../support/deck';
import { expect, ownerTest, test } from '../support/fixtures';
import { boxOf, pick } from '../support/pointer';

const card = (title: string): HeroCard => ({ ...longestHero, title, text: '', label: 'LATEST' });
const link = (page: Page, title: string) => page.getByRole('link', { name: title });
const place = (page: Page, title: string) => page.getByRole('button', { name: title });

const expectShown = async (page: Page, title: string) => {
  await expect(place(page, title)).toHaveAttribute('aria-current', 'true');
  await expect(link(page, title)).toBeInViewport({ ratio: 0.95 });
};

/** The first card of the list stays clear of everything above it. */
async function expectRoom(page: Page): Promise<void> {
  const above = await page
    .locator('.intro > *, .hero-card')
    .evaluateAll((all) => Math.max(...all.map((one) => one.getBoundingClientRect().bottom)));
  const { y } = await boxOf(page.locator('.list .card .face').first());
  expect(y).toBeGreaterThan(above);
}

test('without cards there is no hero, and one card stands still', async ({ page, owner }) => {
  await page.goto('/');
  await expect(page.getByRole('region', { name: 'Latest' })).toHaveCount(0);
  await expectRoom(page);

  await showHero(owner, [card('Only one')]);
  await page.goto('/');
  await expect(link(page, 'Only one')).toHaveAttribute('href', longestHero.url);
  await expect(page.getByRole('region', { name: 'Latest' }).getByRole('button')).toHaveCount(0);
  await expectRoom(page);
});

test('a card comes into sight by its line, by scrolling and with the Tab key', async ({
  page,
  owner,
}) => {
  await showHero(owner, ['One', 'Two', 'Three'].map(card));
  await page.goto('/');
  await expectShown(page, 'One');
  await expectRoom(page);
  await pick(place(page, 'Three'));
  await expectShown(page, 'Three');

  await page.locator('.hero-track').evaluate((track) => track.scrollTo({ left: 0 }));
  await expectShown(page, 'One');
  await link(page, 'One').focus();
  await page.keyboard.press('Tab');
  await expect(link(page, 'Two')).toBeFocused();
  await expectShown(page, 'Two');
});

test.describe('with movement', () => {
  test.use({ reducedMotion: 'no-preference' });

  test('the cards change by themselves until they are paused', async ({ page, owner }) => {
    await showHero(owner, ['One', 'Two'].map(card));
    await page.goto('/');
    /** Lets the line of the shown card fill up at once. */
    const fill = () =>
      page.evaluate(() => {
        for (const animation of document.getAnimations()) {
          if (animation instanceof CSSAnimation && animation.animationName === 'fill') {
            animation.finish();
          }
        }
      });
    await expectShown(page, 'One');
    await fill();
    await expectShown(page, 'Two');
    await fill();
    await expectShown(page, 'One');

    await pick(page.getByRole('button', { name: 'Pause' }));
    const isPaused = () =>
      page.evaluate(() =>
        document
          .getAnimations()
          .filter((one) => one instanceof CSSAnimation && one.animationName === 'fill')
          .every((one) => one.playState === 'paused'),
      );
    expect(await isPaused()).toBe(true);
  });
});

ownerTest('the owner changes the words and the cards of the page', async ({ page }) => {
  await page.goto('/console');
  await pick(page.getByRole('link', { name: 'Edit page' }));
  await page.getByLabel('Note').fill('NOTE // Changed.');
  for (const [index, site] of ['you.substack.com/p/one', 'letterboxd.com/you'].entries()) {
    await pick(page.getByRole('button', { name: /^Add (a|another) card$/ }));
    await expect(page.locator(`[id="hero.${index}.url"]`)).toBeFocused();
    await page.keyboard.type(site);
  }
  await expect(page.getByLabel('Button text').first()).toHaveValue('Open on Substack');

  await pick(page.getByRole('button', { name: 'Save' }));
  await expect(page.getByLabel('Title', { exact: true }).nth(1)).toBeFocused();
  await expect(page.getByText('Give the card a title.')).toHaveCount(2);
  await page.getByLabel('Title', { exact: true }).nth(1).fill('My post');
  await page.getByLabel('Title', { exact: true }).nth(2).fill('My review');
  await pick(page.getByRole('button', { name: 'Move My review earlier' }));
  await pick(page.getByRole('button', { name: 'Save' }));
  await pick(page.getByRole('link', { name: 'See the page' }));

  await expect(page.getByRole('contentinfo')).toContainText('Changed.');
  await expect(page.locator('.hero-title')).toHaveText(['My review', 'My post']);
  await expect(link(page, 'My post')).toHaveAttribute('href', 'https://you.substack.com/p/one');

  await page.goto('/console/page');
  await pick(page.getByText('My review'));
  await pick(page.getByRole('button', { name: 'Remove My review' }));
  await pick(page.getByRole('button', { name: 'Save' }));
  await expect(page.getByText('Saved.')).toBeVisible();
  await page.goto('/');
  await expect(page.locator('.hero-title')).toHaveText(['My post']);
});

ownerTest('the owner picks the theme for every visitor', async ({ page }) => {
  const background = page.locator('html');
  await page.goto('/console/page');
  await expect(page.getByLabel('White')).toBeChecked();
  await pick(page.getByLabel('Black'));
  await expect(background).toHaveCSS('background-color', 'rgb(0, 0, 0)');
  await pick(page.getByRole('button', { name: 'Save' }));
  await expect(page.getByText('Saved.')).toBeVisible();

  await page.context().clearCookies();
  await page.goto('/');
  await expect(background).toHaveCSS('background-color', 'rgb(0, 0, 0)');
});
