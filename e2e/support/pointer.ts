import { test, type Locator, type Page } from '@playwright/test';

type Point = { x: number; y: number };

const STEPS = 12;

/** A phone is used with a finger, a PC with a mouse. */
export const isTouched = (): boolean => test.info().project.use.hasTouch === true;

/** Picks something with a tap or a click. With `trial`, it only checks that nothing is in the way. */
export const pick = (
  target: Locator,
  options?: { position?: Point; trial?: boolean },
): Promise<void> => (isTouched() ? target.tap(options) : target.click(options));

/** Drags something to the middle of something else. */
export const drag = async (from: Locator, to: Locator): Promise<void> =>
  carry(from, await middle(to));

/**
 * Takes something to a point in the window, in small steps like a hand. `beforeDrop` runs while it
 * is still held there.
 */
export async function carry(
  from: Locator,
  to: Point,
  beforeDrop?: () => Promise<unknown>,
): Promise<void> {
  const start = await middle(from);
  const pointer = isTouched() ? await finger(from.page()) : mouse(from.page());
  await pointer.down(start);
  for (let step = 1; step <= STEPS; step += 1) {
    const done = step / STEPS;
    await pointer.move({
      x: start.x + (to.x - start.x) * done,
      y: start.y + (to.y - start.y) * done,
    });
  }
  await beforeDrop?.();
  await pointer.up();
}

async function middle(target: Locator): Promise<Point> {
  const { x, y, width, height } = await boxOf(target);
  return { x: x + width / 2, y: y + height / 2 };
}

/** Where something is in the window, and how large. */
export async function boxOf(target: Locator): Promise<Point & { width: number; height: number }> {
  const box = await target.boundingBox();
  if (box === null) throw new Error(`${target} is not on the screen`);
  return box;
}

type Pointer = {
  down: (at: Point) => Promise<unknown>;
  move: (to: Point) => Promise<unknown>;
  up: () => Promise<unknown>;
};

function mouse({ mouse }: Page): Pointer {
  return {
    down: async ({ x, y }) => {
      await mouse.move(x, y);
      await mouse.down();
    },
    move: ({ x, y }) => mouse.move(x, y),
    up: () => mouse.up(),
  };
}

/** Playwright's own finger only taps, so this one goes through Chromium's protocol. */
async function finger(page: Page): Promise<Pointer> {
  const chromium = await page.context().newCDPSession(page);
  const touch = (type: 'touchStart' | 'touchMove' | 'touchEnd', touchPoints: Point[]) =>
    chromium.send('Input.dispatchTouchEvent', { type, touchPoints });
  return {
    down: (at) => touch('touchStart', [at]),
    move: (to) => touch('touchMove', [to]),
    up: () => touch('touchEnd', []),
  };
}
