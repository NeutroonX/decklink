# Architecture

DECKLINK is one person's link page. Visitors see a deck of cards, one per link.
The owner signs in with a password and adds, edits and arranges the cards.

One Rust binary serves everything. There is no separate frontend server.

| Part            | Choice                                           |
| --------------- | ------------------------------------------------ |
| Server          | Loco 1.4 (Axum 0.8, SeaORM 2, Tera 2)            |
| Database        | SQLite, one file; or Postgres                    |
| Public pages    | Tera templates, plain CSS, a few lines of script |
| Owner's console | Svelte 5 and TypeScript, mounted in a Tera page  |
| Build           | Bun and Vite, output embedded in the binary      |

The public page works with scripts off. Hovering, focusing and the opening of the
deck are CSS. Script only adds the arrow keys, moves the hero cards, keeps DECKLINK red after a click
and counts the visit.

## Folders

```
src/                 the server
  controllers/       thin handlers, one file per area
  deck/              the drawing: every path on a card is computed here
  models/            links and the owner, with their rules
  tasks/             terminal commands (set the password, set the profile)
  views/             what the templates and the API receive
migration/           database schema
config/              one file per environment
assets/views/        Tera templates
assets/static/       served under /static; build/ is Vite's output (not in git)
frontend/src/
  styles/            the design language as CSS, shared by Tera and Svelte
  public/            script for the public page
  console/           the owner's Svelte screens
  shared/            the console's code without a screen: requests, order, layout
tests/               Rust tests; fixtures/art.json is the approved artwork
e2e/                 browser tests, on PC and phone sizes
deploy/              Caddy and systemd files, and a guide for Vercel
docs/                setup.md, design.md and this file
```

## Data

**links**

| Column                     | Rule                                                       |
| -------------------------- | ---------------------------------------------------------- |
| `id`                       | integer key                                                |
| `name`                     | 1 to 24 characters, trimmed                                |
| `slug`                     | unique, made from the first name, never changes afterwards |
| `url`                      | `http` or `https`, has a host, no user info, 2048 at most  |
| `label`                    | 0 to 24 characters, the small text under the name          |
| `symbol`                   | one of the symbols below                                   |
| `size`                     | `small`, `wide` or `full`: 1, 2 or 3 grid columns          |
| `position`                 | order in the deck, from 0, no gaps                         |
| `hidden`                   | hidden cards are only shown to the owner                   |
| `clicks`                   | visits through `/go/{slug}`                                |
| `created_at`, `updated_at` | set by Loco                                                |

Symbols: `camera robot book code play music film game pen mail chat globe`, and the logos
`x threads bluesky mastodon facebook linkedin whatsapp telegram discord tiktok youtube twitch
spotify letterboxd pinterest substack medium github`. One more, `key`, is only drawn on the login
page. The console guesses the symbol from the address (`frontend/src/shared/symbols.ts`).

**owners** holds exactly one row:

| Column          | Rule                                                           |
| --------------- | -------------------------------------------------------------- |
| `handle`        | 1 to 32 characters, the page's title                           |
| `tagline`       | 0 to 80 characters, one line under it                          |
| `badge`         | 0 to 16 plain keyboard characters, in dots on the right        |
| `intro_title`   | 0 to 40 characters above the links                             |
| `intro_text`    | 0 to 280 characters beside it                                  |
| `hero`          | JSON: 0 to 8 hero cards, always saved together                 |
| `note`          | 0 to 240 characters at the foot of the page                    |
| `view`          | `list` or `grid`: how every visitor sees the deck              |
| `theme`         | `white` or `black`: the colours of every page                  |
| `password_hash` | Argon2, null until the owner sets a password                   |
| `session_key`   | random, replaced with every new password; a session carries it |

A hero card is `{label, title, text, url, action, symbol}`: a label in dots (0 to 20 plain keyboard
characters), a title (1 to 60), a text (0 to 120), a web address, the words of its button (0 to 32)
and a symbol. The rules are in `src/models/hero.rs`.

The first migration creates the row with the handle `[YOUR HANDLE]`. `cargo loco db seed`
adds three example links.

**visits** has one row per visit to the page:

| Column    | Rule                                                 |
| --------- | ---------------------------------------------------- |
| `id`      | integer key                                          |
| `visitor` | the random characters from the cookie of the browser |
| `started` | when the visit began, in Unix seconds                |
| `seen`    | when the page was last opened during it              |

## Routes

Public

| Route             | Answer                                                                    |
| ----------------- | ------------------------------------------------------------------------- |
| `GET /`           | the deck                                                                  |
| `POST /visit`     | `204`, counts a visit to the page and names the browser in a cookie       |
| `GET /go/{slug}`  | `302` to the link and one more click; hidden or unknown is the `404` page |
| `GET /robots.txt` | keeps crawlers out of `/go/`, `/visit` and `/console`                     |
| `GET /_health`    | `200` while the server runs, for whoever watches it                       |
| anything else     | the "Signal lost" page with status `404`                                  |

A click is counted once per real visit: `HEAD` requests and prefetches are not counted.
The redirect carries `Cache-Control: no-store` and no referrer path.

The script of the deck sends `POST /visit` once the page is in sight. The signed cookie
`decklink_visitor` holds 32 random characters, goes to `/visit` only and lasts 400 days from the last
visit. A browser that comes back within 30 minutes goes on with its visit. Not counted, and given no
cookie, are the owner while signed in and programs that call themselves a bot, crawler or spider. A
person with two browsers, or with a private window, is two people.

Owner

| Route                          | Answer                                                      |
| ------------------------------ | ----------------------------------------------------------- |
| `GET /console/login`           | the login page; `303` to `/console` when signed in          |
| `POST /console/login`          | form field `password`; `303` to `/console`, `401`, or `429` |
| `POST /console/logout`         | `303` to `/`                                                |
| `GET /console`                 | arrange the deck                                            |
| `GET /console/page`            | edit the words and the hero cards                           |
| `GET /console/links/new`       | add a link                                                  |
| `GET /console/links/{id}/edit` | edit a link                                                 |

Signed out, the console pages answer `303` to `/console/login`.

API, JSON, owner only (`401` with `{"error":"signed_out"}` otherwise)

| Route                            | Body                                                                 | Answer                                      |
| -------------------------------- | -------------------------------------------------------------------- | ------------------------------------------- |
| `PUT /console/api/view`          | `{"view":"grid"}`, or `list`                                         | `204`                                       |
| `PATCH /console/api/page`        | any of `handle tagline badge intro_title intro_text hero note theme` | `204`                                       |
| `GET /console/api/visits`        | none; `?since=` when today began, in Unix seconds                    | `200` and the counts                        |
| `POST /console/api/links`        | `name url label symbol`                                              | `201` and the link                          |
| `PATCH /console/api/links/{id}`  | any of `name url label symbol size hidden`                           | `200` and the link                          |
| `DELETE /console/api/links/{id}` |                                                                      | `204`                                       |
| `PUT /console/api/links/order`   | `{"ids":[3,1,2]}`, every id once                                     | `204`, or `409` if it differs from the deck |

Input that breaks a rule answers `422` with one message per field:
`{"errors":{"url":"Use a web address, like https://example.com."}}`.
An unknown id answers `404` with `{"error":"not_found"}`, an order for another deck `409` with
`{"error":"conflict"}`, and a body that cannot be read `400` with `{"error":"bad_request"}`. A body
over 64 KB is refused with `413`.

The counts in JSON: `{"today": {"visits": 12, "people": 8}, "all": {"visits": 1340, "people": 412}}`.

A link in JSON:

```json
{
  "id": 1,
  "name": "Instagram",
  "slug": "instagram",
  "url": "https://www.instagram.com/you",
  "label": "Photos",
  "symbol": "camera",
  "size": "small",
  "hidden": false,
  "clicks": 128
}
```

## View and theme

The view belongs to the owner. The arrange screen saves it with `PUT /console/api/view`, and every
visitor gets it. The public page has no switch for it.

The theme belongs to the owner as well: `white`, the default, or `black`. It is picked on the "Edit
page" screen and saved with the words. The server writes it on `<html data-theme="white">` of every
page, so there is no flash.

## Templates

`assets/views/`

| File               | Receives                                                                               |
| ------------------ | -------------------------------------------------------------------------------------- |
| `layout.html`      | `page {title, description, url}`, `theme`, `view`, `art`                               |
| `deck.html`        | layout, `owner {handle, tagline, badge, note}`, `intro {title, text}`, `hero`, `slots` |
| `not_found.html`   | layout, `owner`, `stack`                                                               |
| `login.html`       | layout, `error` (text or none), `stack`                                                |
| `console.html`     | layout, `screen` (`arrange`, `page` or `editor`), `data`                               |
| `macros/deck.html` | components for the drawing: `card`, `from_above`, `from_the_front`, `base`, `icon`     |
| `macros/page.html` | components for the header and the note at the foot                                     |

- `owner.badge` is text in dots, `{text, width, height, panel, lit}` from `src/deck/matrix.rs`, or none.
  `owner.note` is `{label, text}`: what stands before the first `//` is the label, in dots too.
- `hero`: the hero cards, `{label, title, text, url, action, symbol, length}`, with the label in dots
  like the badge.
- `slots`: one per visible link, in order: `{name, href, label, symbol, size, row, depth, order, length}`.
  `symbol` is that symbol's entry from `art.symbols`. `row` is true when the card takes a
  whole row on a phone. `depth` counts the cards below it, `order` is its z-index,
  `length` the characters in its name.
- `slots` is empty for a new deck.
- `stack`: up to three symbols for the closed deck, bottom first, so the first link is on top.
- `art`: the shape of `tests/fixtures/art.json`.
- `data`: JSON for the Svelte screen, already escaped for a `<script>` element.
- `page.url`: the absolute address of the page, from `server.host` in the config.
- `asset(path="src/styles/main.css")`: the built URL of a frontend entry, from Vite's manifest
  (`assets/static/build/manifest.json`). Debug builds read the manifest on every call, so a
  rebuild shows without a restart. Without a manifest the function answers
  `/static/build/<path>` and logs one warning, so the server and its tests run without Bun.

`data` for `arrange`: `{"view": "list", "links": [Link], "art": Art}`.
`data` for `page`: `{"page": {handle, tagline, badge, intro_title, intro_text, hero, note, theme}, "art": Art}`.
`data` for `editor`: `{"link": Link | null, "stack": [symbol name], "art": Art}`, where
`stack` leaves out the link being edited.

## Terminal commands

```
decklink start                                              run the server
decklink task owner:password                                asks for a new password, twice
decklink task owner:profile handle:"Name" tagline:"Text"    also badge, intro_title, intro_text and note
decklink db seed                                            three example links
```

In development, `cargo loco` stands for `decklink`. When its input is not a terminal,
`owner:password` reads the password from the first line, which is what the browser tests use.

## Development and release builds

A development build reads templates and assets from disk. A release build has them inside the
binary: `bun run build`, then `cargo build --release --features embedded`. Files under
`/static/build/assets/` have hashed names and are cached for a year.

## Safety

- The password is set from the terminal, at least ten characters. There is no sign-up and no
  reset by mail.
- Sessions are Loco's signed cookie: `HttpOnly`, `SameSite=Lax`, `Secure` in production.
  Changing the password ends every session.
- Loco's `forgery_protection` refuses state-changing requests from other sites.
- Five wrong passwords from one address (one /64 network for IPv6) close the login for that
  address for fifteen minutes, with `429`. At most two passwords are checked at a time, so a
  flood cannot use up the server's memory.
- `X-Forwarded-For` counts only when the connection comes from this machine, where the proxy runs.
  Nobody else can pretend to be another visitor. On Vercel the proxy is another machine and the only
  way in, so `ONLY_BEHIND_PROXY=true` lets the header count there.
- The server does not start in production without its three settings, or with a session secret of
  less than 32 characters.
- A strict Content-Security-Policy: everything comes from this server, no inline script.
- Only `http` and `https` addresses are ever stored or redirected to.
