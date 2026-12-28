# Putting DECKLINK on Vercel

This needs no server of your own. Vercel builds `Dockerfile.vercel` and starts the program when
somebody visits. The free plan is enough for one page. After five quiet minutes the program stops,
so the next visitor waits a moment longer.

Nothing that such a program writes to its disk is kept. So the links live in a Postgres database at
[Neon](https://neon.com), which also has a free plan.

You need Bun and the project on your computer, and an account at Vercel. Run all commands in the
project's folder.

## 1. Create the project and its database

```sh
bunx vercel login
bunx vercel link --project decklink
bunx vercel install neon --name decklink-db --billing-plan free_v3 \
  --meta region=sin1 --meta auth=false -e production --no-env-pull
```

The last command also gives the project its `DATABASE_URL`. `sin1` is Singapore. If your visitors
are elsewhere, choose another region, here and in `vercel.json`: the program and its database should
be close to each other.

## 2. Tell it its address and its secret

```sh
openssl rand -hex 32 | bunx vercel env add SESSION_SECRET production --sensitive
printf https://decklink.vercel.app | bunx vercel env add HOST production
```

`HOST` is the address people will use. `bunx vercel project ls` shows the one that Vercel chose.

## 3. Set the password and the name

These commands run on your computer and prepare the database online:

```sh
bunx vercel env run -e production -- cargo loco task owner:password
bunx vercel env run -e production -- cargo loco task owner:profile handle:"Your name"
```

## 4. Put it online

```sh
bunx vercel deploy --prod
```

The first time takes about ten minutes. Do the same after every change.

Then log in at `/console/login` and add your links.

## Change or reset the password

You do not need the old password, only your Vercel account. In a terminal, go to the project's
folder and run this, all on one line:

```sh
bunx vercel env run -e production -- cargo loco task owner:password
```

`owner:password` is the name of the command. Type it as it stands, and never put your password
there: the terminal remembers what you run. The command asks for the new one:

```
New password:
The same again:
The password is set. Every browser that was logged in is logged out.
```

- Choose at least ten characters. Nothing shows while you type.
- The new password works at once, without a new deploy. Your links stay as they are.
- "Secret values cannot be pulled" is no problem. This command does not need them.
- If you only see a list with `owner:password` and `owner:profile`, the end of the line got lost.
  Run it again, on one line.
- After five wrong passwords the login stays closed for fifteen minutes, also for the right one.
- On another computer, run `bunx vercel login` and `bunx vercel link --project decklink` first.

## Your own domain

In the project at [vercel.com](https://vercel.com), open Settings, Domains and add
`links.example.com`. Vercel shows a `CNAME` record. Add it where you got the domain, in place of any
record that is there for the same name. A free subdomain, like the ones from devs.surf, also needs
the `TXT` record that Vercel shows, which proves that the name is yours.

When Vercel says that the domain is valid, change `HOST` and deploy again:

```sh
printf https://links.example.com | bunx vercel env update HOST --environment production --yes
bunx vercel deploy --prod
```

## What is different from a server of your own

- The count of wrong passwords is kept in memory. It starts again when the program stops, and every
  running copy counts for itself. So choose a long password.
- `backup.sh` is only for SQLite. Neon keeps a short history of its own that you can go back to.
