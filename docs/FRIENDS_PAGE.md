# The friends' page: what came into the game, on the web

The owner, 2026-12-26, of the overview's page Game: "Do you think we can make a version of it that can update live on the vps, so I can browse it from phone or send it to friends so that can track
progress?"; "Pictures need to be converted to webp and optimized for saving space"; "No need to be highly secured, just make is so people with the link can access it". Kept by Tool - Overview app.

A page of the site itself, `/progress` (the owner, the same day: "as and URL of our current hub, not a separate app"; of the code its address had for some hours: "why is there a has after?").

## What goes from where to where

1. **The overview** (`rust/overview/src/read/friends.rs`) writes `cards.json`: what the page Game shows as "What came in", each with its part of the game, its names, its sentence for friends and its
   pictures. Once it has stood 30 s, it starts the sender; again after 3 minutes, as long as it isn't there. So it goes on by itself while the overview is open; closed, the page stays as it was.
2. **The sender** (`scripts/progress.mjs`) makes each new picture twice by ffmpeg, 1600 wide and 640 wide, WebP at quality 70 and 65, one time only and after everything else the computer does; sends
   what the site lacks, then the list. ffmpeg is a program of the owner's computer, no package of ours.
   What is live and what is to come: the branch `rebuild-image` names the commit whose image the test site runs; the trunk's commits it lacks are to come (`rust/overview/src/read/pushed.rs`).
   GitHub is asked for that branch every two minutes while a push has no image yet, by the overview alone.
3. **The site** (`server/src/friends.ts`) keeps the list and its pictures, takes them from whoever has the key, gives them to whoever asks. A picture no card shows any more is deleted there.
4. **The page** (`progress/page/`) asks for the list again every minute while it is looked at. On a phone the newest is on top; from 900 by 560 points it is the line of time, from left to right. A green line
   stands where the live build ends, each card says **Live** or **To come** (the owner, 2026-12-26: "so my friends and I know which features are to come live and which are already in").

`stargate-build/progress/`, beside the repository and **never in it** (the repository is public): `site.json` (the address, the key), `cards.json`, `sent.json` (what is there now),
`hidden.json` (by the overview's eye), `said.json` (by hand: `{"<commit>": {"says": "...", "names": [...]}}`, or `false`, not for them).

## What holds

- **Open to whoever has its address**, and no account asked: `/progress` is all of it. It is told nowhere else: no page or menu of the site leads to it, no search engine keeps it (`X-Robots-Tag`), no page it
  leads to is told it (`Referrer-Policy`). But who guesses it, or reads it here, sees it: nothing goes there that nobody else may see. The codes its first links had lead to it still.
- **The server knows the key by its SHA-256 alone**; the key goes over https, never on to another address.
- **Nothing of the sessions**: no name of theirs, no turn, token, ticket nor plan; no commit's name; not the words a picture was shown to the owner with; nothing of a picture but what is seen
  (`they_are_told_what_came_in_and_nothing_said_to_the_owner`, `scripts/progress.test.mjs`).
- **The owner takes any card away**: opened on the page Game, its eye. It goes from the site at the next sending, its pictures with it. The chain beside the parts' menu copies the link.
- **A plain sentence**: a commit that names a `Feature:` of the game says it for friends too, `Friends: Ice is clear now: you see the lake's bed through it.` ([workflow, 3](workflow/3-one-session-merges.md)).
  One without shows its names and pictures alone.

## On the server

It is mounted by the site's server at `/progress`, before the site's headers and the tools' guard, where `FRIENDS_KEY_SHA256` is set in CapRover: `node scripts/progress.mjs --setup=https://<the site>/progress`
tells what it is to be. Not set, there is no such page, as on every other server. Its list and pictures lie in `friends/`, beside the database (200 MB of pictures at most); its files are `progress/page/` and
the game's own letters, both copied by the site's `Dockerfile`. It is in no menu, asks for no account, sets no cookie and keeps nothing of who looks at it. A push of the site alone moves no line of what is
live: that goes by the last change of the game on the branch pushed.
