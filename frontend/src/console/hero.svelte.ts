import { guessSymbol, siteName } from '../shared/symbols';
import type { Art, HeroCard, SymbolName } from '../shared/types';

/** A hero card while its fields are filled in. What the owner leaves open follows the address. */
export class HeroDraft {
  label = $state('');
  title = $state('');
  text = $state('');
  url = $state('');
  picked = $state<SymbolName>();
  typedAction = $state<string>();
  /** Added on this page, so its fields are open from the start. */
  readonly isNew: boolean;
  readonly #art: Art;

  constructor(art: Art, card?: HeroCard) {
    this.#art = art;
    this.isNew = card === undefined;
    if (!card) return;
    this.label = card.label;
    this.title = card.title;
    this.text = card.text;
    this.url = card.url;
    this.picked = card.symbol;
    this.typedAction = card.action;
  }

  get symbol(): SymbolName {
    return this.picked ?? guessSymbol(this.url) ?? 'globe';
  }

  get action(): string {
    const site = siteName(this.url, this.#art);
    return this.typedAction ?? (site ? `Open on ${site}` : '');
  }

  /** What is sent to the server. */
  get fields(): HeroCard {
    const { label, title, text, url, action, symbol } = this;
    return { label, title, text, url, action, symbol };
  }
}
