#!/bin/sh
# Copies the database while DECKLINK keeps running, and keeps the newest 14 copies.
# Usage: backup.sh [database] [folder]
set -eu

database=${1:-/var/lib/decklink/decklink.sqlite}
folder=${2:-/var/backups/decklink}
keep=14

# The copies hold the hash of the password, so nobody else may read them.
umask 077

# A copy gets its name when it is complete. What a failed run left behind goes first.
unfinished="$folder/unfinished"
rm -f "$unfinished"
sqlite3 "file:$database?mode=ro" "VACUUM INTO '$unfinished'"
mv "$unfinished" "$folder/decklink-$(date +%Y-%m-%d-%H%M%S).sqlite"

# The names sort by date: everything before the last ones is old.
find "$folder" -name 'decklink-*.sqlite' -print0 | sort -z | head -z -n "-$keep" | xargs -0 -r rm --
