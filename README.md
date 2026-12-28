# DECKLINK

DECKLINK is a page with all your links, for one person, on your own server. Every link is a card in
a deck; you log in with a password to add, change and arrange the cards.

<p>
  <img src="docs/screens/pc.png" width="76%" alt="The deck on a computer: three links, each with its card. The card of Reddit is plugged in and red." />
  <img src="docs/screens/phone.png" width="22%" alt="The same deck on a phone." />
</p>

## Start it on your own computer

You need four things:

- [Git](https://git-scm.com)
- [Rust](https://rustup.rs) 1.94 or newer
- [Bun](https://bun.sh)
- a C compiler, which most systems have: `sudo apt install build-essential` on Debian and Ubuntu,
  `xcode-select --install` on a Mac

Then, in a terminal:

1. Get the code and go into its folder.

   ```sh
   git clone https://github.com/NeutroonX/decklink.git
   cd decklink
   ```

2. Build the styles and scripts.

   ```sh
   bun install
   bun run build
   ```

3. Make the database, with three example links in it. This first `cargo` command takes a few
   minutes, because it builds the server.

   ```sh
   cargo loco db seed
   ```

4. Choose a password of at least ten characters. It is asked twice and does not show while you type.

   ```sh
   cargo loco task owner:password
   ```

5. Start the server.

   ```sh
   cargo loco start
   ```

Your page is now at <http://localhost:5150>. To change it, log in at
<http://localhost:5150/console/login>. Ctrl+C in the terminal stops the server.

Forgot the password? Run step 4 again. Your links, your password and your name are in the
files whose names begin with `decklink_development.sqlite`. Delete them to start over from step 3.

For the page online, see [deploy/README.md](deploy/README.md) (`sudo decklink task owner:password`) or
[Change or reset the password](deploy/vercel.md#change-or-reset-the-password) for Vercel.

## Change the words on the page

Log in, open "Edit page" on the arrange screen, change what you like and press "Save". There you find the
name, the line under it, the badge, the intro, the hero cards, the footer and the theme (white or black).

The words can be set from the terminal as well:

```sh
cargo loco task owner:profile handle:"Your name" tagline:"My photos, my threads, my bookshelf."
```

## Commands for every day

| To                                                 | Run                                           |
| -------------------------------------------------- | --------------------------------------------- |
| start the server                                   | `cargo loco start`                            |
| rebuild styles and scripts whenever a file changes | `bun run watch`                               |
| test the server                                    | `cargo test --workspace`                      |
| test the scripts                                   | `bun run test`                                |
| test everything in a browser                       | `cargo build && bun run build && bun run e2e` |
| check types and format                             | `bun run check && cargo clippy --workspace`   |
| format all files                                   | `bun run format && cargo fmt --all`           |

While you work, keep `cargo loco start` and `bun run watch` open in two terminals. Reload the page to
see a changed template, style or script; restart the server after a change in Rust code.

The browser tests need their own browser. Get it once with
`bun run --cwd e2e playwright install --only-shell chromium`.

## Folders

- `src/`, `migration/`, `config/`: the server, its database and its settings
- `assets/views/`: the pages
- `frontend/`: styles, scripts and the owner's screens
- `tests/`, `e2e/`: tests of the server, and tests in a browser
- `deploy/`: files and guides for putting it online

[docs/architecture.md](docs/architecture.md) explains how the parts fit together, and
[docs/design.md](docs/design.md) the design.

## Put it online

[deploy/README.md](deploy/README.md) goes from an empty Linux server to a page with its own address
and HTTPS. [deploy/vercel.md](deploy/vercel.md) puts it on Vercel instead, without a server of your own.

## License

DECKLINK is free to use, change and share under the [MIT license](LICENSE).
