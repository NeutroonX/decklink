/** The same list with one item taken out and put back at another place. */
export function moved<Item>(list: readonly Item[], from: number, to: number): Item[] {
  return list.toSpliced(from, 1).toSpliced(to, 0, ...list.slice(from, from + 1));
}

/** The same items in the order of these ids. */
export function inOrder<Item extends { id: number }>(
  list: readonly Item[],
  ids: readonly number[],
): Item[] {
  return list.toSorted((a, b) => ids.indexOf(a.id) - ids.indexOf(b.id));
}
