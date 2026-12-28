#!/usr/bin/env bash
# Starts DECKLINK for the browser tests: a new database, the example links, a password and a name.
# playwright.config.ts sets PORT, HOST, PASSWORD, HANDLE and TAGLINE.
# DECKLINK_BIN names the program, from this folder. Without it, that is the debug build.
set -euo pipefail

cd "$(dirname "$0")"
decklink=$(realpath -e "${DECKLINK_BIN:-../target/debug/decklink}")

# A debug build reads its config, templates and assets from the project's folder.
cd ..

folder=$(mktemp -d)
trap 'rm -rf "$folder"' EXIT

# With the settings of the real server, which nothing else tries before it is online.
export LOCO_ENV=production
export SESSION_SECRET=only-for-the-browser-tests-0123456789
export DATABASE_URL="sqlite://$folder/decklink.sqlite?mode=rwc"

"$decklink" db seed
"$decklink" task owner:password <<<"$PASSWORD"
"$decklink" task owner:profile handle:"$HANDLE" tagline:"$TAGLINE"
"$decklink" start
