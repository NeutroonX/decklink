import { expect, test } from 'bun:test';
import { inOrder, moved } from '../src/shared/order';

test('an item moves to an earlier or a later place', () => {
  const list = ['a', 'b', 'c', 'd'];
  expect(moved(list, 0, 2)).toEqual(['b', 'c', 'a', 'd']);
  expect(moved(list, 0, 3)).toEqual(['b', 'c', 'd', 'a']);
  expect(moved(list, 3, 0)).toEqual(['d', 'a', 'b', 'c']);
  expect(moved(list, 1, 1)).toEqual(list);
  expect(list).toEqual(['a', 'b', 'c', 'd']);
});

test('items are put in the order of the ids', () => {
  const links = [{ id: 1 }, { id: 2 }, { id: 3 }];
  expect(inOrder(links, [3, 1, 2])).toEqual([{ id: 3 }, { id: 1 }, { id: 2 }]);
  expect(links).toEqual([{ id: 1 }, { id: 2 }, { id: 3 }]);
});
