import type { Locator, Page } from '@playwright/test';
import { boxOf, isTouched, pick } from './pointer';

/** The cards on the public page, in their order. */
export const cards = (page: Page): Locator => page.getByRole('main').getByRole('link');

export const card = (page: Page, name: string): Locator =>
  page.getByRole('main').getByRole('link', { name });

/** The card as it is drawn in the list, away from its name. */
export const drawing = (page: Page, name: string): Locator => card(page, name).locator('svg');

/** The switch at the top of the public page. */
export const tool = (page: Page, name: string): Locator =>
  page.getByRole('navigation', { name: 'Theme' }).getByRole('link', { name });

/** The name of the machine, on the base of the list or in the bar under the grid. */
export const machine = (page: Page): Locator => page.locator('.base-word, .base-bar .wordmark');

/** Waits until nothing on the page moves any more. */
export async function settled(page: Page): Promise<void> {
  await page.waitForFunction(() => document.getAnimations().length === 0);
}

/**
 * Follows a card in the list as a visitor does: a mouse is over the card first, and the card plugs
 * in before the button goes down. This picks the upper right edge, which the card then leaves.
 */
export async function follow(page: Page, name: string): Promise<void> {
  const target = drawing(page, name);
  const { width, height } = await boxOf(target);
  const position = { x: width * 0.76, y: height * 0.26 };
  if (!isTouched()) {
    await target.hover({ position });
    await settled(page);
  }
  await pick(target, { position });
}
