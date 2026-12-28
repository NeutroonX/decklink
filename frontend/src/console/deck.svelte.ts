import { ApiError, orderLinks, showAs, updateLink } from '../shared/api';
import { nextSize } from '../shared/layout';
import { inOrder, moved } from '../shared/order';
import { SaveQueue } from '../shared/queue';
import type { Link, View } from '../shared/types';

/** Survives the reload after the deck was changed elsewhere. */
const CHANGED_ELSEWHERE = 'deck-changed-elsewhere';

const idsOf = (links: readonly Link[]) => links.map(({ id }) => id);

/** The deck on the arrange screen. A change shows at once and is saved right after. */
export class Deck {
  links = $state.raw<readonly Link[]>([]);
  /** How visitors see the deck, and the owner while arranging it. */
  view = $state<View>('list');
  /** The id of the card that is picked. */
  heldId = $state<number>();
  /** What a screen reader says. */
  news = $state('');
  problem = $state('');
  readonly saves = new SaveQueue((error) => this.#undo(error));

  /** The links and the view as the server has them, and the order it was sent last. */
  #saved: readonly Link[];
  #savedView: View;
  #sentOrder: string;

  constructor(links: readonly Link[], view: View) {
    this.links = links;
    this.view = view;
    this.#savedView = view;
    this.#saved = links;
    this.#sentOrder = idsOf(links).join();
    if (sessionStorage.getItem(CHANGED_ELSEWHERE)) {
      sessionStorage.removeItem(CHANGED_ELSEWHERE);
      this.problem = 'The deck was changed in another window, so it was loaded again.';
    }
  }

  get held(): Link | undefined {
    return this.links.find(({ id }) => id === this.heldId);
  }

  indexOf(id: number): number {
    return this.links.findIndex((link) => link.id === id);
  }

  /** Puts a card at another place. Nothing is saved until `saveOrder`. */
  place(from: number, to: number): void {
    this.links = moved(this.links, from, to);
  }

  /** Moves a card one place earlier or later. */
  step(id: number, by: 1 | -1): void {
    const from = this.indexOf(id);
    const to = from + by;
    if (to < 0 || to >= this.links.length) return;
    this.place(from, to);
    this.saveOrder(id);
  }

  /** Saves the order after a card has moved, unless the card came back to its old place. */
  saveOrder(movedId: number): void {
    const ids = idsOf(this.links);
    if (ids.join() === this.#sentOrder) return;
    this.#sentOrder = ids.join();
    const index = ids.indexOf(movedId);
    this.news = `${this.links[index]?.name}, place ${index + 1} of ${ids.length}`;
    this.#save('order', async () => {
      await orderLinks(ids);
      this.#saved = inOrder(this.#saved, ids);
    });
  }

  resize({ id, name, size: current }: Link): void {
    const size = nextSize(current);
    const resized = (links: readonly Link[]) =>
      links.map((link) => (link.id === id ? { ...link, size } : link));
    this.links = resized(this.links);
    this.news = `${name}, ${size}`;
    this.#save(`size of ${id}`, async () => {
      await updateLink(id, { size });
      this.#saved = resized(this.#saved);
    });
  }

  show(view: View): void {
    if (view === this.view) return;
    this.view = view;
    this.news = `Visitors see the ${view}`;
    this.#save('view', async () => {
      await showAs(view);
      this.#savedView = view;
    });
  }

  #save(thing: string, save: () => Promise<void>): void {
    this.problem = '';
    this.saves.add(thing, save);
  }

  #undo(error: unknown): void {
    this.links = this.#saved;
    this.view = this.#savedView;
    this.#sentOrder = idsOf(this.#saved).join();
    if (error instanceof ApiError && error.status === 401) {
      location.assign('/console/login');
      return;
    }
    if (error instanceof ApiError && (error.status === 409 || error.status === 404)) {
      sessionStorage.setItem(CHANGED_ELSEWHERE, 'yes');
      location.reload();
      return;
    }
    this.problem = 'That did not save, so the deck is back as it was.';
  }
}
