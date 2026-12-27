# Design language

## Rules

1. **One picture.** The page is a deck. Every link is a card, and the wordmark is engraved in
   the base it stands on. Nothing is drawn that is not part of the machine.
2. **One move.** Picking a card plugs it in: the card slides into its socket, the signal runs
   along the wire, and the name lights up. Holding a card pulls it out. An empty place is a
   dashed outline.
3. **One colour.** White, black and red. Red only ever means live, so problems are written in
   black. The black theme swaps white and black.
4. **One typeface.** Stack Sans Notch, whose cuts echo the notches on the cards. The name of a
   link is the biggest thing on the page.
5. **One unit.** The drawing is measured in `--u`, 1px in a window of 1440 by 900. A larger or
   smaller window shows the same picture at another size. Phones have their own unit and layout.
6. **Words.** Short, plain and in sentence case. A button says what it does: "Add to deck",
   "Remove for good".

## Where things live

| File                | What it styles                                                      |
| ------------------- | ------------------------------------------------------------------- |
| `styles/tokens.css` | colours, type, the unit, the `--phone` breakpoint                    |
| `styles/base.css`   | page, header, tools, buttons, focus                                  |
| `styles/card.css`   | the parts of a card and its states                                   |
| `styles/list.css`   | the deck from above, the base                                        |
| `styles/grid.css`   | the cards from the front, the base as a bar                          |
| `styles/solo.css`   | pages with one card: log in, add, edit, dead link                    |
| `styles/form.css`   | fields and the symbol picker                                         |
| `styles/arrange.css`| what only the owner sees on the deck                                 |
| `styles/motion.css` | all movement, only without `prefers-reduced-motion`                  |

All paths come from `src/deck/` on the server, as `art`. Templates and Svelte never contain a
path of their own.

## States of a slot

A slot is one card with its socket, wire and name. Parts read their colours from the slot.

| Class or state                 | Meaning                                                 |
| ------------------------------ | ------------------------------------------------------- |
| `.slot`                        | at rest                                                  |
| `.slot.link` and hover or focus| plugged in, public pages, no script                      |
| `.plugs > .slot`               | plugged in while its `.button` is hovered or focused     |
| `.slot.live`                   | plugged in, set by script (edit)                         |
| `.slot.held`                   | red and pulled out, on the arrange screen                |
| `.slot.off`                    | hidden from visitors, grey with the light off            |

Inline custom properties a slot needs: `--length` (characters in the name), and in list view
also `--order` (z-index) and `--depth` (cards below it).

## Markup

Icons are `art.icons.*`. Leave out an empty path.

```html
<svg class="icon" aria-hidden="true" width="20" height="20" viewBox="0 0 96 96" stroke-width="10">
  <path d="{line}" /><path d="{solid}" fill="currentColor" stroke="none" />
</svg>
```

Sizes: tools 20 with stroke 10; back and next 18 with stroke 11; dots and plus 24 with stroke 12.

### Page and header

```html
<div class="page">
  <header class="header">
    <div>
      <h1 class="title">Handle</h1>
      <p class="tagline">My photos, my threads, my bookshelf.</p>
    </div>
    <nav class="toolbar" aria-label="View">
      <a class="tool" href="/?view=list" aria-current="true">icon <span class="wide-only">List</span></a>
      <a class="tool" href="/?view=grid">icon <span class="wide-only">Grid</span></a>
      <a class="tool" href="/?theme=black" aria-label="Switch to black">icon</a>
    </nav>
  </header>
  <main class="list">…</main>
  <footer class="hint">Arrow keys to move, Enter to open</footer>
</div>
```

In the console the switches are buttons with `aria-pressed`. On its pages the theme switch is
`wide-only`, "Done" is `<a class="button small">`, and the arrange screen's header is
`class="header arrange"`.

### The card from above

```html
<svg class="card-art" aria-hidden="true" viewBox="{card.view_box}">
  <g class="card">
    <path class="side" d="{card.side}" />
    <path class="face" d="{card.face}" />
    <g transform="{card.projection}">
      <path class="etch" d="{symbol.bus}" />
      <path class="etch" d="{symbol.etching}" />
      <path class="via" d="{symbol.vias}" />
      <path class="light" d="{card.light}" />
      <path class="glyph" d="{card.pins}" />
      <path class="glyph" d="{symbol.shape}" fill-rule="evenodd" transform="{card.placement}" />
    </g>
  </g>
  <g class="socket">
    <path class="socket-side" d="{socket.side}" /><path class="socket-top" d="{socket.top}" />
  </g>
  <g class="socket">
    <g class="lead-side"><path class="lead" d="{socket.lead_side.wire}" /><path class="node" d="{socket.lead_side.node}" /></g>
    <g class="lead-top"><path class="lead" d="{socket.lead_top.wire}" /><path class="node" d="{socket.lead_top.node}" /></g>
  </g>
</svg>
```

The arrange screen and the login page use `lead_top_long` in place of `lead_top`. A missing card
is `<g class="card"><path class="ghost" d="{card.face}" /></g>`; the place for a new link adds
`<path class="glyph" d="{plus.shape}" transform="{plus.placement}" />` inside that group.

### List view

```html
<a class="slot link" href="/go/reddit" style="--length: 6; --order: 12; --depth: 1">
  <span class="name">Reddit</span>
  <span class="label">Threads</span>
  <span class="wire" aria-hidden="true"></span>
  card from above
</a>
```

After the last slot comes the base. `rise`, `height`, `step`, `left` and `width` are in
`art.base`; with `n` cards lying on it the viewBox is
`{left} {-(rise + step * n)} {width} {height + step * n}`.

```html
<div class="base" aria-hidden="true">
  <svg viewBox="…">
    <path class="side" d="{base.side}" /><path class="face" d="{base.face}" />
    <g transform="{base.word_placement}"><path class="base-word" d="{wordmark.shape}" /></g>
    <!-- closed deck: card number i, from 1 at the bottom -->
    <g transform="translate(0 {-step * i})">the group with class "card" from above</g>
  </svg>
</div>
```

### Grid view

```html
<a class="slot link" href="/go/reddit" data-size="wide" data-row style="--length: 6">
  <span class="flat" style="--reach: {symbol.reach}">
    <svg class="flat-bus" aria-hidden="true" viewBox="{flat.view_box}"><path class="etch" d="{flat.bus}" /></svg>
    <svg class="flat-tracks" aria-hidden="true"><rect style="--start: 44.3; --level: 195" />…</svg>
    <svg class="flat-symbol" aria-hidden="true" viewBox="{flat.view_box}">
      etch (symbol.etching), via, light, glyph as above, without the bus and the pins
    </svg>
    <svg class="flat-tab" aria-hidden="true" viewBox="{flat.tab.view_box}">
      <path class="tab-side" d="{flat.tab.side}" /><path class="tab-face" d="{flat.tab.face}" />
      <path class="tab-edge" d="{flat.tab.edge}" /><path class="glyph" d="{card.pins}" />
    </svg>
  </span>
  <svg class="flat-socket" aria-hidden="true" viewBox="{flat.socket.view_box}">
    <path class="socket-side" d="{flat.socket.side}" /><path class="socket-top" d="{flat.socket.top}" />
  </svg>
  <span class="caption"><span class="name">Reddit</span><span class="label">Threads</span></span>
</a>
```

The page ends with the base from the front:
`<footer class="base-bar"><svg class="wordmark" role="img" aria-label="DECKLINK" …/><span class="wide-only">Arrow keys to move, Enter to open</span></footer>`.

### Arrange

`<main class="list arranging">` or `<main class="grid arranging">`. Slots are `div`s without
`link`, grid slots have no `flat-socket`, and the held one has `held`.

```html
<div class="slot held" style="…">
  <button class="grip" type="button" aria-label="Move Reddit">dots</button>
  <span class="name">Reddit</span>
  <span class="visits">128 visits</span>
  <span class="controls">
    <button class="tool" type="button" aria-label="Move Reddit earlier">back</button>
    <button class="tool" type="button" aria-label="Move Reddit later">next</button>
    <button class="tool" type="button" aria-label="Change width of Reddit">Small</button> <!-- grid only -->
    <a class="tool" href="/console/links/2/edit" aria-label="Edit Reddit">Edit</a>
  </span>
  <span class="wire" aria-hidden="true"></span>
  card from above
</div>
```

In the grid the grip, name, visits and controls sit inside `.caption`. In list view the two
arrows carry `turned`, because earlier is up. Small text under a name: `No visits yet`,
`1 visit`, `128 visits`, or `Hidden`.

The place for a new link comes last: `<a class="slot add" href="/console/links/new">` with
`<span class="add-mark">plus</span>`, the name "Add a link", a wire and the dashed card. In the
grid it is `.flat` around one svg with `art.plus.shape`, and takes the free columns of the last
row on a PC and a whole row on a phone.

On a phone the held card's name and controls are in
`<div class="held-bar"><span class="held-name">Reddit</span><span class="controls">…</span></div>`.
With nothing held it says "Select a card to edit it" and offers "Log out". On a PC "Log out" is a
`.tool` in `<footer class="console-foot">`.

### One card

`<main class="list solo plugs">` for the login page, `list solo editor plugs` for adding,
`list solo editor` for editing, `list solo lost` for a dead link. One slot, then the form, then the base with the closed deck
(`wide-only` around it on add and edit).

```html
<div class="slot live" style="--length: 6">
  <label class="field-label" for="name">Name</label>
  <input class="name name-input" id="name" maxlength="24" size="6" autocomplete="off" />
  <span class="caret" aria-hidden="true"></span>
  <span class="label phone-only">Threads</span>
  <span class="wire" aria-hidden="true"></span>
  card from above
</div>
<div class="fields">
  <div><label class="field-label" for="url">Address</label><input class="field-input" id="url" /></div>
  <div><label class="field-label" for="label">Small text</label><input class="field-input" id="label" /></div>
  <fieldset class="whole-row">
    <legend class="field-label">Symbol</legend>
    <div class="symbols"><label class="symbol" title="Camera"><input type="radio" name="symbol" value="camera" /><svg viewBox="0 0 96 96" aria-hidden="true">…</svg></label>…</div>
  </fieldset>
</div>
<div class="actions"><button class="button">Save</button><button class="tool">Hide</button><button class="tool">Remove</button></div>
<p class="note">Forgot it? Reset it from the server.</p>
```

The password field is `name name-input password`. A problem with a field is
`<p class="field-problem" id="url-problem">` under it, tied to the field with `aria-describedby`
and `aria-invalid`. A problem with the whole form is `<p class="note problem" role="alert">`.

## Words on the screens

| Screen        | Title             | Line under it                                                      | Actions                                      |
| ------------- | ----------------- | ------------------------------------------------------------------ | -------------------------------------------- |
| Deck          | the handle        | the tagline                                                        | List, Grid, theme                            |
| Dead link     | the handle        | the tagline                                                        | theme, "See all links"                       |
| Log in        | Log in            | Only you can change this deck.                                     | "Back to the deck" ("Back" on a phone), Log in |
| Arrange, PC   | Arrange your deck | Drag a card to move it. Select one to edit it.                     | List, Grid, theme, Done, Log out             |
| Arrange, phone| Arrange           | Drag the dots to move a card. Tap it to edit.                      | List, Grid, Done, Log out                    |
| Add           | Add a link        | Fill in the card, then plug it in.                                 | Cancel, theme, "Add to deck"                 |
| Edit          | Edit link         | Your changes show on the card.                                     | Cancel, theme, Save, Hide or Show, Remove    |

The dead link shows the name "Signal lost" with the label "No such link". Remove asks once more:
"Remove for good" or "Keep it".
