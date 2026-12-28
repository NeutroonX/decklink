import type { Page } from '@playwright/test';
import { fillDeck, longest, longestHero, readDeck, showAs, showHero } from '../support/deck';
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

/** In every window, nothing is cut off at the sides and every text has room. */
async function expectToFit(page: Page, isMobile: boolean, screens: string[]): Promise<void> {
  for (const window of isMobile ? handheld : computers) {
    await page.setViewportSize(window);
    for (const screen of screens) {
      await page.goto(screen);
      const { cutOff, broken, covered } = await page.evaluate(async () => {
        await document.fonts.ready;
        const { clientWidth } = document.documentElement;
        const cutOff = [...document.querySelectorAll('h1, p, a, button, input, svg, .name')]
          // The next hero cards look in from the side, on purpose.
          .filter((element) => !element.closest('.hero-track li:not(:first-child)'))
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
        const hero = document.querySelector('.hero-card');
        const symbol = hero?.querySelector('.hero-symbol .glyph')?.getBoundingClientRect();
        const covered = [...(hero?.querySelectorAll('.lettering, span') ?? [])]
          .filter((element) => {
            const text = document.createRange();
            text.selectNodeContents(element);
            const lines = element.matches('svg') ? element.getClientRects() : text.getClientRects();
            return [...lines].some(
              ({ right, top, bottom }) =>
                symbol && right > symbol.left && top < symbol.bottom && bottom > symbol.top,
            );
          })
          .map((element) => element.className.toString() || element.outerHTML);
        return { cutOff, broken, covered };
      });
      const place = `${screen} in a window ${window.width} wide`;
      expect.soft(cutOff, `${place} is cut off`).toEqual([]);
      expect.soft(broken, `${place} breaks a name`).toEqual([]);
      expect.soft(covered, `${place} has text under the symbol`).toEqual([]);
    }
  }
}

test('the pages for visitors fit every window', async ({ page, owner, isMobile }) => {
  await fillDeck(owner);
  await showHero(owner, [longestHero, longestHero]);
  await expectToFit(page, isMobile, ['/', '/nothing-here', '/console/login']);
  await showAs(owner, 'grid');
  await expectToFit(page, isMobile, ['/']);
});

ownerTest('the pages for the owner fit every window', async ({ page, owner, isMobile }) => {
  await fillDeck(owner);
  await showHero(owner, [longestHero, longestHero]);
  const link = (await readDeck(owner)).find(({ name }) => name === longest.name);
  await expectToFit(page, isMobile, [
    '/console',
    '/console/page',
    '/console/links/new',
    `/console/links/${link?.id}/edit`,
  ]);
  await showAs(owner, 'grid');
  await expectToFit(page, isMobile, ['/console']);
});
