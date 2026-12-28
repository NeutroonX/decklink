/** What the server sends and accepts. docs/architecture.md describes it. */

/** The symbols a card can have, in the order they are offered. */
export const SYMBOLS = [
  'camera',
  'robot',
  'book',
  'code',
  'play',
  'music',
  'film',
  'game',
  'pen',
  'mail',
  'chat',
  'globe',
  'x',
  'threads',
  'bluesky',
  'mastodon',
  'facebook',
  'linkedin',
  'whatsapp',
  'telegram',
  'discord',
  'tiktok',
  'youtube',
  'twitch',
  'spotify',
  'letterboxd',
  'pinterest',
  'substack',
  'medium',
  'github',
] as const;

export type SymbolName = (typeof SYMBOLS)[number];

export type Size = 'small' | 'wide' | 'full';
export type View = 'list' | 'grid';
export type Theme = 'white' | 'black';

export interface Link {
  id: number;
  name: string;
  slug: string;
  url: string;
  label: string;
  symbol: SymbolName;
  size: Size;
  hidden: boolean;
  clicks: number;
}

/** The fields of a link that are typed or picked in the editor. */
export type LinkFields = Pick<Link, 'name' | 'url' | 'label' | 'symbol'>;

/** An icon has outlines, filled parts, or both. */
export interface IconArt {
  line: string;
  solid: string;
}

export interface SymbolArt {
  label: string;
  shape: string;
  etching: string;
  vias: string;
  bus: string;
  reach: number;
}

export interface Lead {
  wire: string;
  node: string;
}

/** Every path of the drawing, computed in src/deck/ on the server. */
export interface Art {
  card: {
    view_box: string;
    face: string;
    side: string;
    light: string;
    pins: string;
    projection: string;
    placement: string;
  };
  socket: {
    side: string;
    top: string;
    lead_side: Lead;
    lead_top: Lead;
    lead_top_long: Lead;
  };
  flat: {
    view_box: string;
    bus: string;
    tracks: { start: number; level: number }[];
    tab: { view_box: string; side: string; face: string; edge: string };
  };
  base: {
    face: string;
    side: string;
    left: number;
    width: number;
    rise: number;
    height: number;
    step: number;
    word_placement: string;
  };
  plus: { shape: string; placement: string };
  symbols: Record<SymbolName, SymbolArt>;
  icons: Record<'list' | 'grid' | 'dots' | 'back' | 'next' | 'plus', IconArt>;
  wordmark: { view_box: string; shape: string };
}

/** How often the page was opened, and by how many people. */
export interface Count {
  visits: number;
  people: number;
}

export interface Visits {
  today: Count;
  all: Count;
}

export interface ArrangeData {
  /** How visitors see the deck. */
  view: View;
  links: Link[];
  art: Art;
}

/** One of the large cards above the links. */
export interface HeroCard {
  label: string;
  title: string;
  text: string;
  url: string;
  action: string;
  symbol: SymbolName;
}

/** Everything around the links that the owner can change. */
export interface PageFields {
  handle: string;
  tagline: string;
  badge: string;
  intro_title: string;
  intro_text: string;
  hero: HeroCard[];
  note: string;
  theme: Theme;
}

export interface PageData {
  page: PageFields;
  art: Art;
}

export interface EditorData {
  link: Link | null;
  stack: SymbolName[];
  art: Art;
}
