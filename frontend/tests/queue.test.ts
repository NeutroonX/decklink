import { afterEach, beforeEach, expect, jest, test } from 'bun:test';
import { SaveQueue } from '../src/shared/queue';

const REST = 300;
/** Longer than any rest. */
const LATER = 1000;

/** Saves that are answered by hand, and what has been sent so far. */
function server() {
  const sent: string[] = [];
  const answers: { good: () => void; bad: (error: Error) => void }[] = [];
  const save = (what: string) => () => {
    sent.push(what);
    return new Promise<void>((good, bad) => answers.push({ good, bad }));
  };
  const answer = async (error?: Error) => {
    const next = answers.shift();
    if (error) next?.bad(error);
    else next?.good();
    await jest.advanceTimersByTimeAsync(0);
  };
  return { sent, save, answer };
}

const failed = jest.fn();
let queue: SaveQueue;

beforeEach(() => {
  jest.useFakeTimers();
  failed.mockClear();
  queue = new SaveQueue(failed, REST);
});

afterEach(() => {
  jest.useRealTimers();
});

test('a change is sent at once', () => {
  const { sent, save } = server();
  queue.add('order', save('order 1'));
  expect(sent).toEqual(['order 1']);
});

test('quick repeats are grouped, and only the last one is sent after the rest', async () => {
  const { sent, save, answer } = server();
  queue.add('order', save('order 1'));
  await answer();
  queue.add('order', save('order 2'));
  queue.add('order', save('order 3'));
  await jest.advanceTimersByTimeAsync(REST - 1);
  expect(sent).toEqual(['order 1']);
  await jest.advanceTimersByTimeAsync(1);
  expect(sent).toEqual(['order 1', 'order 3']);
});

test('nothing is sent while the server has not answered', async () => {
  const { sent, save, answer } = server();
  queue.add('order', save('order 1'));
  queue.add('order', save('order 2'));
  await jest.advanceTimersByTimeAsync(LATER);
  expect(sent).toEqual(['order 1']);
  await answer();
  expect(sent).toEqual(['order 1', 'order 2']);
});

test('saves of different things do not replace each other', async () => {
  const { sent, save, answer } = server();
  queue.add('order', save('order'));
  queue.add('size of 1', save('size of 1'));
  queue.add('size of 2', save('size of 2'));
  await jest.advanceTimersByTimeAsync(REST);
  await answer();
  await jest.advanceTimersByTimeAsync(REST);
  await answer();
  expect(sent).toEqual(['order', 'size of 1', 'size of 2']);
});

test('after a failure nothing else is sent, until there is a new change', async () => {
  const { sent, save, answer } = server();
  const error = new Error('no');
  queue.add('order', save('order 1'));
  queue.add('order', save('order 2'));
  await answer(error);
  await jest.advanceTimersByTimeAsync(LATER);
  expect(failed.mock.calls).toEqual([[error]]);
  expect(sent).toEqual(['order 1']);

  queue.add('order', save('order 3'));
  expect(sent).toEqual(['order 1', 'order 3']);
});

test('finishing takes no rests and tells when everything is saved', async () => {
  const { sent, save, answer } = server();
  queue.add('order', save('order 1'));
  queue.add('order', save('order 2'));
  queue.add('size', save('size'));
  const done = queue.finish();
  await answer();
  expect(sent).toEqual(['order 1', 'order 2']);
  await answer();
  expect(sent).toEqual(['order 1', 'order 2', 'size']);
  await answer();
  expect(await done).toBe(true);
});

test('finishing tells when a save failed', async () => {
  const { save, answer } = server();
  queue.add('order', save('order'));
  const done = queue.finish();
  await answer(new Error('no'));
  expect(await done).toBe(false);
});

test('there is nothing to finish when nothing is being saved', async () => {
  const { save, answer } = server();
  expect(queue.finish()).toBeUndefined();
  queue.add('order', save('order'));
  await answer();
  await jest.advanceTimersByTimeAsync(REST);
  expect(queue.finish()).toBeUndefined();
});

test('the next changes are grouped again after finishing', async () => {
  const { sent, save, answer } = server();
  queue.add('order', save('order 1'));
  const done = queue.finish();
  await answer();
  await done;
  queue.add('order', save('order 2'));
  await answer();
  queue.add('order', save('order 3'));
  expect(sent).toEqual(['order 1', 'order 2']);
});

test('a page that goes away sends what still waits, once', async () => {
  const { sent, save, answer } = server();
  queue.add('order', save('order 1'));
  queue.add('order', save('order 2'));
  queue.add('size', save('size'));
  queue.flush();
  queue.flush();
  expect(sent).toEqual(['order 1', 'order 2', 'size']);
  await answer();
  await jest.advanceTimersByTimeAsync(LATER);
  expect(sent).toHaveLength(3);
});
