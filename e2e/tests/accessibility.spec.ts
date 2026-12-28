import type { Page } from '@playwright/test';
import { readDeck, showAs } from '../support/deck';
import { expect, ownerTest, test } from '../support/fixtures';

/** How far around a control its focus may show, in pixels. */
const MARGIN = 12;

/** What a control is called, or for a field, what it is known by. */
const nameOf = (control: Element): string =>
  control.ariaLabel ?? (control.id || String(control.textContent).trim());

/**
 * Walks through the page with the Tab key, and returns the names of all stops. Every stop has to
 * look different with the focus on it.
 */
async function walk(page: Page): Promise<string[]> {
  // Some pages begin with the focus on a field. The walk begins at the top.
  await page.locator('body').evaluate((body) => {
    body.tabIndex = -1;
    body.focus();
  });
  const focus = page.locator(':focus');
  const stops: string[] = [];
  await page.keyboard.press('Tab');
  while ((await focus.count()) > 0) {
    stops.push(await focus.evaluate(nameOf));
    const { control, clip } = await focus.evaluate((element, margin) => {
      const { x, y, width, height } = element.getBoundingClientRect();
      return {
        control: element.outerHTML.slice(0, 80),
        clip: {
          x: x - margin,
          y: y - margin,
          width: width + 2 * margin,
          height: height + 2 * margin,
        },
      };
    }, MARGIN);
    const focused = await page.screenshot({ clip });
    await focus.evaluate((element) => (element as HTMLElement).blur());
    const plain = await page.screenshot({ clip });
    expect.soft(focused.equals(plain), `the focus does not show on ${control}`).toBe(false);
    await page.keyboard.press('Tab');
  }
  return stops;
}

async function expectAccessible(page: Page): Promise<void> {
  await expect(page.getByRole('heading', { level: 1 })).toHaveCount(1);
  for (const control of await page.locator('a, button, input').filter({ visible: true }).all()) {
    await expect.soft(control).toHaveAccessibleName(/\S/);
  }

  const stops = await walk(page);
  // Of the symbols only the picked one is a stop, the arrow keys lead to the others.
  const controls = page
    .locator('a, button, input:not([type="radio"]), input:checked')
    .filter({ visible: true });
  for (const control of await controls.all()) {
    expect.soft(stops, 'the stops of the Tab key').toContain(await control.evaluate(nameOf));
  }
}

for (const [name, address, view] of [
  ['the deck as a list', '/', 'list'],
  ['the deck as a grid', '/', 'grid'],
  ['a dead link', '/nothing-here', 'list'],
  ['the login page', '/console/login', 'list'],
] as const) {
  test(`${name} has a heading, named controls and a visible focus`, async ({ page, owner }) => {
    await showAs(owner, view);
    await page.goto(address);
    await expectAccessible(page);
  });
}

for (const [name, address, view] of [
  ['the arrange screen as a list', '/console', 'list'],
  ['the arrange screen as a grid', '/console', 'grid'],
  ['the form for the page', '/console/page', 'list'],
  ['the form for a new link', '/console/links/new', 'list'],
] as const) {
  ownerTest(
    `${name} has a heading, named controls and a visible focus`,
    async ({ page, owner }) => {
      await showAs(owner, view);
      await page.goto(address);
      await expectAccessible(page);
    },
  );
}

ownerTest(
  'the form for a link has a heading, named controls and a visible focus',
  async ({ page, owner }) => {
    const [link] = await readDeck(owner);
    await page.goto(`/console/links/${link?.id}/edit`);
    await expectAccessible(page);
  },
);
