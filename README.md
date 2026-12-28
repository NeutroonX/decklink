# DECKLINK

A link page for one person, drawn as a machine. Every link is a card in a deck, and picking one plugs
it into its socket. One Rust program serves all of it: the page, the drawing, the login and the screens
to edit it.

<p>
  <img src="docs/screens/pc.png" width="76%" alt="The deck on a computer: three links, each with its card. The card of Reddit is plugged in and red." />
  <img src="docs/screens/phone.png" width="22%" alt="The same deck on a phone." />
</p>

This page explains how it is built. To run it yourself, see [docs/setup.md](docs/setup.md).

## Idea

Most link pages are a column of buttons with a tracker behind each one. This one is a single picture,
and three rules hold it together:

- **One picture.** Nothing is on the page that is not part of the machine. The name of the product is
  engraved in the base that the cards stand on.
- **One move.** The card slides into its socket, the signal runs along the wire, the name lights up.
- **One colour.** White, black and red. Red means live and nothing else, so even error messages are
  black. The one exception is the name on the base, which lights up when you touch it.

The page loads nothing from another site: no analytics, no font service, no CDN.

## Stack

| Part            | Made with                                          |
| --------------- | -------------------------------------------------- |
| Server          | Rust, Loco 1.4 on Axum 0.8                         |
| Database        | SQLite or Postgres, through SeaORM 2               |
| Public pages    | Tera 2 templates, plain CSS, 2 kB of script        |
| Owner's screens | Svelte 5 and TypeScript                            |
| Build           | Bun and Vite 8, with the result inside the program |
| Tests           | Cargo, Bun and Playwright                          |

Visitors never download Svelte. It is only on the screens behind the login, where dragging cards
around needs it.

## Request

What happens when somebody opens the page:

```mermaid
flowchart LR
  V[Visitor] --> R[Route]
  R --> F[Frame: owner, address, templates]
  R --> L[(Visible links)]
  F --> T[Tera template]
  L --> S[Slots] --> T
  A[Art, drawn once] --> T
  T --> H[Finished HTML]
```

1. The **frame** is an Axum extractor. Every page takes it as an argument and gets the owner, the
   address of the page and the templates, so no handler has to collect them.
2. The links become **slots**: the link plus everything its place in the deck decides, such as how many
   cards lie below it and whether it needs a whole row on a phone.
3. Tera puts the slots, the owner's words and the drawing together. The answer is a complete page that
   works with scripts turned off.

Handlers stay short. The rules for the data live in `src/models/`, and what a template receives is a
typed struct in `src/views/`.

## Drawing

There are no image files for the cards. `src/deck/` calculates every line from a few measures: a board
from its middle to its edge, the thickness, the eight pins on the connector.

The list looks at the deck from above, at an angle. That camera is one short function:

```rust
pub fn seen((u, v): Point, z: f64) -> Point {
    (ACROSS * (u - v), DOWN * (u + v) - z)
}
```

`u` and `v` run along the two edges of a board and `z` is the height over it. With `ACROSS` at 0.9 and
`DOWN` at 0.35, every corner of every card, socket and base goes through it, which is why they all fit
together. What lies flat on a card, such as its symbol, is drawn from straight above and tilted by the
same numbers as an SVG matrix.

The result is one value called `art`. It is computed once, when the first page needs it, and both the
templates and the Svelte screens read it. No template, component or stylesheet has a path of its own.

A test compares every value of `art` with the approved drawing in `tests/fixtures/art.json`. If a number
changes by accident, the test names the exact line that moved.

## Symbols

Thirty symbols can go on a card: twelve general ones like a camera or a book, and eighteen logos. Each is
etched with fine tracks that suit it. The lens has light paths leaving it, the robot has a comment thread
and radio waves.

When you type an address, the editor picks the symbol from it. `letterboxd.com` gets the three dots of
Letterboxd before you reach the next field.

## Dots

The badge, the labels on the hero cards and `SYS.NOTE` look like a dot-matrix display. They are not a
font. `src/deck/matrix.rs` holds five columns of seven dots for each of the 95 signs on a plain keyboard,
one byte per column.

The trick is in how a dot is drawn: as a line without length and with round ends. So a whole word is one
short SVG path, and it still reads as normal text to a screen reader.

## Layout

<img src="docs/screens/grid.png" alt="The same links as a grid, with a hero card for the latest post above them." />

The owner picks a **list** or a **grid** for all visitors. Both show the same cards, once from above and
once from the front.

Everything is measured in one unit, `--u`. It is one pixel in a window of 1440 by 900 and grows or
shrinks with the window, so a small laptop and a large screen show the same picture. A phone has its own
unit and its own layout: the wire leaves the socket at the top instead of the side.

Names can be up to 24 characters long. The server counts them and passes the number to the CSS, which
sets long names smaller so that they always fit.

In the phone's grid, small cards stand in pairs. If an odd number of them is left over, the first one
takes a whole row, so there is never a gap.

## Motion

Plugging in a card is pure CSS. A card, its socket and its wire read their colours and positions from
variables on the slot around them. Pointing at a link only changes those variables, and every part follows
on its own.

In the list this had a catch. A card that slides away from under the pointer is no longer pointed at, so
it would slide back, and then away again. An invisible outline stays behind and keeps the pointer.

All movement is in one file, `motion.css`, inside a check for people who asked their system for less
motion. They get the same page, standing still.

## Hero

Up to eight large cards can stand above the links, for the latest post or review. Without any, the
section is not on the page at all.

With two or more they change by themselves, and there is no timer in the script. The line under the
shown card fills up as a CSS animation of six seconds. When it ends, the next card comes. So whatever
pauses the line pauses the cards: a pointer, the keyboard, a finger, the pause button.

## Console

The owner has three screens: arrange the deck, edit a link, edit the page. The server sends their data
along as JSON inside the page, so a screen is there at once instead of loading first.

**Dragging.** The card stays under the pointer at the exact point where you took it. For every place in
the deck, the code works out where that point would be, and the nearest place wins. The present place
gets a small advantage of eight pixels, so a card does not flicker between two places in a shaky hand. On
a phone you drag by the dots, because anywhere else a finger scrolls.

**Saving.** There is no save button on the arrange screen. Changes show at once and go into a queue that
sends one at a time. If you move a card five times quickly, the later order replaces the one still
waiting. If a save fails, the deck goes back to what the server has and says so.

**Problems.** The server checks all fields before it answers, and the form shows each message under its
own field. The rules exist once, on the server.

## Data

Three tables are enough.

- **links** has one row per card: name, address, small text, symbol, size, position, hidden, visits.
- **owners** has exactly one row: the words on the page, the view, the theme, the hero cards and the
  password hash.
- **visits** has one row per visit to the page: a random text for the browser, when it came and when it
  was last seen.

A new order is only accepted if it names every card exactly once. If the deck was changed in another
window in the meantime, the answer is `409` and the screen loads the deck again. Changes that depend on
the order take a lock before they read, on SQLite and on Postgres, so two of them cannot mix.

The name of a link also becomes its short address, such as `/go/reddit`. That never changes afterwards,
even if you rename the link, so shared addresses keep working.

## Visits

A card leads to `/go/reddit`, which counts the visit and sends the visitor on. The database adds the one,
so two visits at the same moment both count.

Browsers sometimes open a link early, before anybody clicks. They say so in a header, and those requests
are not counted. Neither are the checks that only ask whether a page exists. For a card, the database
keeps only a number: not who followed it, and not when.

The page itself counts visits and people, today and in all, and the owner sees both on the arrange
screen. An address on the internet is a bad name for a person: a phone changes it all the time, and a
whole family can share one. So each browser gets a random text in a cookie, and that is what counts as
one person. It says nothing about them, no address is stored, and nobody but this server sees it.

- Whoever comes back within half an hour is still on the same visit, so a reload does not count.
- A small script reports the visit once the page is in sight. Most programs that fetch pages never run it.
- The owner does not count while logged in.
- The day starts at midnight where the owner is, because their browser says when that was.

## Safety

- **Password.** Hashed with Argon2 and set from the terminal. There is no sign-up and no reset by mail
  that could be attacked.
- **Guessing.** Five wrong passwords close the login for that address for fifteen minutes. An IPv6
  visitor owns a huge block of addresses, so there the whole block counts as one.
- **Floods.** At most two passwords are checked at a time, because each check takes about 20 MB of
  memory.
- **Sessions.** A session carries a random key from the owner's row. A new password replaces the key,
  which logs out every browser at once.
- **Scripts.** A strict Content-Security-Policy allows files from this server only, and no script inside
  the page.
- **Addresses.** Only `http` and `https` links are stored, so a card can never start a script.
- **Start.** In production the server refuses to start with a missing setting or a short secret.

`unsafe` code is forbidden in the whole project.

## Build

Vite turns the styles, scripts and fonts into files with a hash in their name and writes a list of them.
The server reads that list to find the current file. Because a changed file always has a new name,
browsers may keep each one for a year.

For a release, the templates and all these files are compiled into the program. What gets deployed is
one file and its config.

During development the same server reads templates and files from disk, so a change shows after a reload.

## Tests

- **Rust tests** check the rules, the drawing and every route against a real database.
- **Unit tests** check the scripts of the console: the queue, the dragging, the forms.
- **Browser tests** use the finished page like a person would, once as a computer and once as a phone.

Some of the browser tests are less usual. One opens every screen in seven window sizes and fails if
anything is cut off at the side. One walks through each page with the Tab key and compares pictures to
prove that the focus is visible. One fails if a page asks any other site for anything.

GitHub Actions runs all of them on every push to `main` and on every pull request.

## Hosting

It runs in two ways:

- **On a small Linux server**, behind Caddy, with systemd and a daily backup. The database is one SQLite
  file.
- **On Vercel**, as a container with a Postgres database.

The code is the same for both. The address of the database decides which one is used, and the tables are
created or updated when the server starts.

## Folders

```
src/deck/        the drawing
src/models/      links and owner, with their rules
src/controllers/ the routes
src/extractors/  what a route can ask for: the frame, the owner, a link
src/views/       what templates and API receive
assets/views/    templates
frontend/        styles, public scripts, Svelte screens
migration/       database schema
tests/  e2e/     tests of the server, tests in a browser
deploy/          files and guides for going online
```

## More

- [docs/setup.md](docs/setup.md): run it, set a password, everyday commands
- [docs/architecture.md](docs/architecture.md): every table, route and template
- [docs/design.md](docs/design.md): the rules of the design
- [deploy/README.md](deploy/README.md) and [deploy/vercel.md](deploy/vercel.md): put it online

DECKLINK is free to use, change and share under the [MIT license](LICENSE).
