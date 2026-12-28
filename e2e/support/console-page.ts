import type { Locator, Page } from '@playwright/test';
import { expect } from './fixtures';
import { pick } from './pointer';

/** The dots that move a card. */
export const grip = (page: Page, name: string): Locator =>
  page.getByRole('button', { name: `Move ${name}`, exact: true });

/** Selects a card on the arrange screen, which brings up its controls. */
export const hold = (page: Page, name: string): Promise<void> =>
  pick(page.getByRole('main').getByText(name, { exact: true }));

export const press = (page: Page, name: string): Promise<void> =>
  pick(page.getByRole('button', { name, exact: true }));

export async function showGrid(page: Page): Promise<void> {
  await press(page, 'Grid view');
  await expect(page.getByRole('button', { name: 'Grid view' })).toHaveAttribute(
    'aria-pressed',
    'true',
  );
}

/** Changes something and waits until the server has stored it. */
export async function stored(page: Page, action: () => Promise<void>): Promise<void> {
  const answer = page.waitForResponse((response) => response.url().includes('/console/api/'));
  await action();
  expect((await answer).ok()).toBe(true);
}

/** The cards on the arrange screen are these, in this order. */
export async function expectArranged(page: Page, names: string[]): Promise<void> {
  // The buttons that move a held card are named "Move Reddit earlier" and "Move Reddit later".
  const grips = page.getByRole('button', { name: /^Move (?!.* (?:earlier|later)$)/ });
  await expect
    .poll(() => grips.evaluateAll((all) => all.map((one) => one.ariaLabel)))
    .toEqual(names.map((name) => `Move ${name}`));
}
