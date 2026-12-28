# Design language

## Rules

1. **One picture.** The page is a deck. Every link is a card, and the wordmark is engraved in the
   base it stands on. Nothing is drawn that is not part of the machine.
2. **One move.** Picking a card plugs it in: the card slides into its socket, the signal runs along
   the wire, and the name lights up. Holding a card pulls it out. An empty place is a dashed
   outline.
3. **One colour.** White, black and red. Red only ever means live, so problems are written in black.
   The black theme swaps white and black; the owner picks it for the whole page.
4. **One typeface.** Stack Sans Notch, whose cuts echo the notches on the cards. The name of a link
   is the biggest thing on the page.
5. **One unit.** The drawing is measured in `--u`, 1px in a window of 1440 by 900. A larger or
   smaller window shows the same picture at another size. Phones have their own unit and layout.
6. **Words.** Short, plain and in sentence case. A button says what it does: "Add to deck", "Remove
   for good".

## Where things live

The paths of the drawing are computed in `src/deck/` and reach the pages as `art`. No template,
component or stylesheet contains a path of its own.

The markup exists twice, once for each side, with the same classes:

| What                        | Public pages                    | Console                         |
| --------------------------- | ------------------------------- | ------------------------------- |
| cards, sockets, base, icons | `assets/views/macros/deck.html` | `frontend/src/console/drawing/` |
| header and tools            | `assets/views/macros/page.html` | in each screen                  |
| screens                     | `assets/views/*.html`           | `frontend/src/console/*.svelte` |

The styles in `frontend/src/styles/` serve both:

| File          | What it styles                                      |
| ------------- | --------------------------------------------------- |
| `tokens.css`  | colours, type, the unit, the `--phone` breakpoint   |
| `base.css`    | page, header, tools, buttons, focus                 |
| `card.css`    | the parts of a card and its states                  |
| `list.css`    | the deck from above, the base                       |
| `grid.css`    | the cards from the front, the base as a bar         |
| `solo.css`    | pages with one card: log in, add, edit, dead link   |
| `form.css`    | fields and the symbol picker                        |
| `arrange.css` | what only the owner sees on the deck                |
| `motion.css`  | all movement, only without `prefers-reduced-motion` |

## A slot

A slot is one card with its socket, its wire and its name. The parts read their colours and places
from custom properties of the slot, so a state only changes those:

| Class or state                  | Meaning                                                  |
| ------------------------------- | -------------------------------------------------------- |
| `.slot`                         | at rest, beside the socket                               |
| `.slot.link` and hover or focus | plugged in, on the public pages, without script          |
| `.plugs > .slot`                | plugged in while the form's button is hovered or focused |
| `.slot.live`                    | plugged in: a visible card on the edit page, a sent one  |
| `.slot.held`                    | red and pulled out, on the arrange screen                |
| `.slot.off`                     | hidden from visitors: grey, with the light off           |

A slot needs `--length`, the characters in its name, because long names are set smaller. In the list
it also needs `--order`, its z-index, and `--depth`, the number of cards below it.

In the list, cards overlap. Only what is drawn takes the pointer, not the empty row around it. A
card that is plugged in has left the place where it was picked, so on the public page an invisible
outline, `.footprint`, stays there and keeps the pointer. Without it the card would jump back and
forth.

## Two views

**List** shows the deck from above. The wire runs from the name to the socket; on a phone it goes up
to the name, or to the small text under it. The base comes last, at the bottom, and a small deck
grows up from it. When the page opens, the cards rise out of the base.
On pages with one card, the first three cards of the deck lie closed on the base.

**Grid** shows the same cards from the front, each above its socket. A card takes one, two or three
of three columns. A phone has two columns, and `data-row` marks the cards that take a whole row
there: wide and full ones, those with a long name, and the first of an odd number of narrow ones, so
no gap is left. The page ends with the base from the front, as a bar.

The owner picks one of the two for all visitors.

## Hero cards

Up to eight boards from the front stand above the links, for the latest post, review or article. One
card takes the whole width. With more, the next one looks in from the side and the cards change by
themselves every six seconds. A line under them fills up for the shown card: it is a CSS animation,
and its end brings the next card. So whatever stops the line stops the cards: a pointer or the focus
on a card, a finger on the track, the pause button. With less motion asked for they only move by hand,
and without scripts they can still be scrolled.

## Dots

Three things are set in dots, seven high, as on a dot-matrix display: the badge opposite the
tagline, the label of a hero card, and the label of the note at the foot of the page. From dot to dot is always a whole number of
pixels, so all dots look the same. The badge also shows the dots that are off; the labels are too
small for them.

The name DECKLINK on the base turns red under the pointer. A click or a tap keeps it red until the
next one. It is the only red that does not mean live.

## Arranging

The arrange screen has the same slots with a grip, the visits and the controls of the held card. The
card is dragged anywhere with a mouse and by its dots with a finger, because anywhere else a finger
scrolls. Under the name stands `No visits yet`, `1 visit`, `128 visits` or `Hidden`.

The place for a new link comes last. In the grid it takes the free columns of the last row, and a
whole row on a phone.

On a phone the controls of the held card are in a bar at the bottom, in reach of the thumb. With
nothing held it says "Select a card to edit it" and offers "Log out".

## Forms

The name is typed on the wire, as large as it will be. A problem with a field stands under it and is
tied to it with `aria-describedby` and `aria-invalid`; a problem with the whole form has
`role="alert"`. "Hide" and "Show" save the form as "Save" does. "Remove" asks once more, in place:
"Remove for good" or "Keep it".

## Words on the screens

| Screen         | Title             | Line under it                                           | Actions                                        |
| -------------- | ----------------- | ------------------------------------------------------- | ---------------------------------------------- |
| Deck           | the handle        | the tagline                                             | none                                           |
| Dead link      | the handle        | the tagline                                             | "See all links"                                |
| Log in         | Log in            | Only you can change this deck.                          | "Back to the deck" ("Back" on a phone), Log in |
| Arrange, PC    | Arrange your deck | Drag a card to move it. Select one to edit it.          | List, Grid, Edit page, Done, Log out           |
| Arrange, phone | Arrange           | Drag the dots to move a card. Tap it to edit.           | List, Grid, Edit page, Done, Log out           |
| Edit page      | Edit page         | The words, the cards and the colours around your links. | Back, Save                                     |
| Add            | Add a link        | Fill in the card, then plug it in.                      | Cancel, "Add to deck"                          |
| Edit           | Edit link         | Your changes show on the card.                          | Cancel, Save, Hide or Show, Remove             |

The dead link shows the name "Signal lost" with the small text "No such link".

Controls without a visible text, and controls that would sound alike, have a name of their own:
"Switch to black", "Move Reddit", "Move Reddit earlier", "Small, change width of Reddit", "Edit Reddit".
