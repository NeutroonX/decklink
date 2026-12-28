import type { Page } from '@playwright/test';
import { press } from '../support/console-page';
import { expect, ownerTest, test } from '../support/fixtures';
import { pick } from '../support/pointer';
import { password } from '../support/server';

// Every test comes from an address of its own, because the login closes for one that guesses.
let visitors = 0;
test.use({
  extraHTTPHeaders: ({}, use, { workerIndex }) => {
    visitors += 1;
    return use({ 'X-Forwarded-For': `10.0.${workerIndex}.${visitors}` });
  },
});

async function logIn(page: Page, password: string): Promise<void> {
  await page.getByLabel('Password').fill(password);
  const answer = page.waitForEvent('load');
  await press(page, 'Log in');
  await answer;
}

for (const screen of ['/console', '/console/links/new', '/console/links/1/edit']) {
  test(`a stranger on ${screen} is sent to the login page`, async ({ page }) => {
    await page.goto(screen);
    await expect(page).toHaveURL('/console/login');
    await expect(page.getByRole('heading', { name: 'Log in' })).toBeVisible();
  });
}

test('the owner logs in and out', async ({ page, isMobile }) => {
  await page.goto('/console');
  await logIn(page, password);
  await expect(page).toHaveURL('/console');
  const title = isMobile ? 'Arrange' : 'Arrange your deck';
  await expect(page.getByRole('heading', { name: title, exact: true })).toBeVisible();

  await press(page, 'Log out');
  await expect(page).toHaveURL('/');
  await page.goto('/console');
  await expect(page).toHaveURL('/console/login');
});

ownerTest('the login page lets an owner who is logged in pass', async ({ page }) => {
  await page.goto('/console/login');
  await expect(page).toHaveURL('/console');
});

test('the login page leads back to the deck', async ({ page }) => {
  await page.goto('/console/login');
  await pick(page.getByRole('link', { name: 'Back' }));
  await expect(page).toHaveURL('/');
});

test('a wrong password is refused, and five of them close the login', async ({ page }) => {
  const problem = page.getByRole('alert');
  const field = page.getByLabel('Password');
  await page.goto('/console/login');
  for (let guess = 1; guess <= 5; guess += 1) {
    await logIn(page, `guess number ${guess}`);
    await expect(problem).toHaveText('That password is wrong.');
    await expect(field).toHaveAttribute('aria-invalid', 'true');
    await expect(field).toHaveAccessibleDescription('That password is wrong.');
  }
  await logIn(page, password);
  await expect(problem).toContainText('Too many wrong passwords.');
  await page.goto('/console');
  await expect(page).toHaveURL('/console/login');
});
