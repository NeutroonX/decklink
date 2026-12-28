import type { Page } from '@playwright/test';
import { fillDeck, longest, readDeck } from '../support/deck';
import { expect, ownerTest, test } from '../support/fixtures';

/** Phones upright and on their side, and a tablet. */
const handheld = [
  { width: 320, height: 640 },
  { width: 390, height: 844 },
  { width: 844, height: 390 },
  { width: 768, height: 1024 },
];

const computers = [
  { width: 1024, height: 768 },
  { width: 1440, height: 900 },
  { width: 1920, height: 1080 },
];

/** In every window, nothing is cut off at the sides and every name has room. */
async function expectToFit(page: Page, isMobile: boolean, screens: string[]): Promise<void> {
  for (const window of isMobile ? handheld : computers) {
    await page.setViewportSize(window);
    for (const screen of screens) {
      await page.goto(screen);
      const { cutOff, broken } = await page.evaluate(async () => {
        await document.fonts.ready;
        const { clientWidth } = document.documentElement;
        const cutOff = [...document.querySelectorAll('h1, p, a, button, input, svg, .name')]
          .filter((element) => {
            const { left, right } = element.getBoundingClientRect();
            return element.checkVisibility() && (left < 0 || right > clientWidth);
          })
          .map((element) => element.outerHTML.slice(0, 100));
        // One line, or two small ones under a card on the arrange screen.
        const broken = [...document.querySelectorAll('.slot .name')]
          .filter((name) => {
            const text = document.createRange();
            text.selectNodeContents(name);
            const caption = name.closest('.arranging .caption');
            const { height } = text.getBoundingClientRect();
            return text.getClientRects().length > 1 && height > (caption?.clientHeight ?? 0);
          })
          .map((name) => name.textContent);
        return { cutOff, broken };
      });
      const place = `${screen} in a window ${window.width} wide`;
      expect.soft(cutOff, `${place} is cut off`).toEqual([]);
      expect.soft(broken, `${place} breaks a name`).toEqual([]);
    }
  }
}

test('the pages for visitors fit every window', async ({ page, owner, isMobile }) => {
  await fillDeck(owner);
  await expectToFit(page, isMobile, [
    '/?view=list',
    '/?view=grid',
    '/nothing-here',
    '/console/login',
  ]);
});

ownerTest('the pages for the owner fit every window', async ({ page, owner, isMobile }) => {
  await fillDeck(owner);
  const link = (await readDeck(owner)).find(({ name }) => name === longest.name);
  await expectToFit(page, isMobile, [
    '/console?view=list',
    '/console?view=grid',
    '/console/links/new',
    `/console/links/${link?.id}/edit`,
  ]);
});
