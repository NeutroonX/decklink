#!/bin/sh
# Runs a DECKLINK command the way the service does: as the same user, with the same settings.
# Installed as /usr/local/bin/decklink. For example: sudo decklink task owner:password
set -eu

set -a
. /etc/decklink.env
LOCO_ENV=production
set +a

cd /opt/decklink
exec runuser -u decklink -- ./decklink "$@"
