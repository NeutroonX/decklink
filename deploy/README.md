# Putting DECKLINK online

This takes you from an empty server to a page at your own address, with HTTPS. You need:

- a small Linux server that is always on. These steps are for Debian 12 or newer, and Ubuntu 24.04
  or newer.
- a domain name. `links.example.com` stands for yours, and `server` for the server's address.

On the server, [Caddy](https://caddyserver.com) answers visitors and takes care of HTTPS. It passes
them on to DECKLINK, which systemd keeps running.

| What                   | Where on the server                                       |
| ---------------------- | --------------------------------------------------------- |
| the program            | `/opt/decklink`                                           |
| its settings           | `/etc/decklink.env`                                       |
| the database           | `/var/lib/decklink/decklink.sqlite`                       |
| copies of the database | `/var/backups/decklink`                                   |
| commands               | `sudo decklink ...`, the same as `cargo loco ...` at home |

## 1. Point the name at the server

At the company where you bought the domain, add an `A` record for `links.example.com` with the
server's IPv4 address, and an `AAAA` record if it has an IPv6 address. Ports 80 and 443 have to be
open. With ufw: `sudo ufw allow 80,443/tcp`.

## 2. Build the program on your own computer

The server needs neither Rust nor Bun, only the finished program. A program that was built on a newer
Linux than the server's does not start there, so build it in a container with an old enough one:

```sh
git clone https://github.com/NeutroonX/decklink.git
cd decklink
bun install
bun run build
podman run --rm -v "$PWD":/app -w /app docker.io/library/rust:1-bookworm \
  cargo build --release --features embedded --target-dir target/server
```

Docker works the same way. Your computer and the server need the same kind of processor.

Copy the program, its config and this folder to the server:

```sh
ssh server mkdir -p decklink
scp -r target/server/release/decklink config deploy server:decklink/
```

## 3. Install it

The rest happens on the server, in the folder you just copied:

```sh
cd decklink
sudo apt update && sudo apt install caddy sqlite3

sudo useradd --system --home-dir /var/lib/decklink --shell /usr/sbin/nologin decklink
sudo install -d -o decklink -g decklink -m 700 /var/backups/decklink
sudo install -D -t /opt/decklink decklink deploy/backup.sh
sudo install -D -m 644 -t /opt/decklink/config config/production.yaml
sudo install deploy/decklink.sh /usr/local/bin/decklink
sudo install -m 644 -t /etc/systemd/system deploy/*.service deploy/*.timer
sudo install -m 600 deploy/decklink.env.example /etc/decklink.env
```

Open the settings with `sudo nano /etc/decklink.env`. Fill in your address and a secret, which
`openssl rand -hex 32` makes for you. Then start DECKLINK and the nightly copy of the database:

```sh
sudo systemctl daemon-reload
sudo systemctl enable --now decklink decklink-backup.timer
```

Set your password and your name. The third line adds three example links, if you want them:

```sh
sudo decklink task owner:password
sudo decklink task owner:profile handle:"Your name" tagline:"One line under it"
sudo decklink db seed
```

If you ever forget the password, the first of these lines sets a new one.

## 4. Open it to visitors

Put your address into the Caddyfile and give it to Caddy:

```sh
sed -i 's/links.example.com/your.address.here/' deploy/Caddyfile
sudo install -m 644 deploy/Caddyfile /etc/caddy/Caddyfile
sudo systemctl reload caddy
```

Your page is now at `https://links.example.com`, and the login at
`https://links.example.com/console/login`. The first visit can take a few seconds, while Caddy gets
the certificate. If something is wrong, `sudo journalctl -u decklink -u caddy -n 50` shows why.

## Update

On your own computer, get the new version with `git pull`, then build and copy it as in step 2. On the
server, copy the database, install the new version and start it. The old program stays next to the new
one as `decklink~`:

```sh
cd decklink
sudo systemctl start decklink-backup
sudo install --backup=simple -t /opt/decklink decklink deploy/backup.sh
sudo install -m 644 -t /opt/decklink/config config/production.yaml
sudo install deploy/decklink.sh /usr/local/bin/decklink
sudo install -m 644 -t /etc/systemd/system deploy/*.service deploy/*.timer
sudo systemctl daemon-reload
sudo systemctl restart decklink
```

If the page does not come back, `sudo journalctl -u decklink -n 50` shows why. This starts the old
version again:

```sh
sudo mv /opt/decklink/decklink~ /opt/decklink/decklink
sudo systemctl restart decklink
```

If the old version does not start either, the new one had already changed the database. Restore the copy
from before the update, as described below.

## Backup

Every night the database is copied to `/var/backups/decklink`, and the newest 14 copies are kept.
`sudo systemctl start decklink-backup` makes one right now, and `sudo ls /var/backups/decklink` lists
them.

These copies are on the same disk as the database. Fetch one to your own computer now and then. It
holds your password in scrambled form, so keep it to yourself:

```sh
ssh -t server 'sudo cp /var/backups/decklink/NAME.sqlite . && sudo chown $USER NAME.sqlite'
scp server:NAME.sqlite .
ssh server rm NAME.sqlite
```

## Restore

Choose a copy, and put it in the place of the database:

```sh
sudo systemctl stop decklink
sudo rm -f /var/lib/decklink/decklink.sqlite-wal /var/lib/decklink/decklink.sqlite-shm
sudo install -o decklink -g decklink -m 600 \
  /var/backups/decklink/NAME.sqlite /var/lib/decklink/decklink.sqlite
sudo systemctl start decklink
```

The copy also brings back the password from its day. If you have changed it since, set the new one
again with `sudo decklink task owner:password`.

To move to another server, do steps 1 to 4 there. Then bring a copy over with `scp NAME.sqlite server:`
and restore it, with `NAME.sqlite` in place of `/var/backups/decklink/NAME.sqlite`.
