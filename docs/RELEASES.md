# The game's releases: one build, for the page and the launcher

How the site takes a new version of the game and gives it to whoever has its address. The owner, 2026-12-29: "Can we have both the browser version AND a way to download the standalone game, from the
VPS itself? [...] The browser version would follow the uploaded build too". The plan and what is left of it: [One release](rust-plan/17-in-the-browser/06-one-release-and-a-launcher.md). Built: the site's
part, `server/src/releases.ts` (its tests: `server/test/releases.test.ts`, `releaseMade.ts` making small ones), and the owner's computer's, `scripts/release.mjs`.

## The commands

**On the owner's word alone**, as a push. From the repository, on the owner's computer:

| Command | What it does |
|---|---|
| `node scripts/release.mjs` | Makes a release of the trunk as it is and sends it: the next two, one after the other |
| `node scripts/release.mjs make` | Builds the Windows game and the page from one commit (`--of=`, else `rust-conversion`'s last), has the game compile every shader and lays their code beside it, opens the game and the launcher once (stopped if one draws nothing; the page too with `--open-page`, six minutes), packs them. Nothing leaves the computer; the two pictures are in `looked/` |
| `node scripts/release.mjs send` | Sends what was made, only what the site lacks, and makes it the current one; then looks that the site gives its page. A file cut on the way is sent again |
| `node scripts/release.mjs back` | The site goes back to the release before; the same again returns to the later one |
| `node scripts/release.mjs there` | What the site has |
| `... --dev` | The same words for Dev, the game being made (`a0.3.0-dev`), for whoever picked it in the launcher: the friends' release stays as it is. What was made for one is never sent as the other |
| `... --fix`, `... --big`, `... --finished` | Of `live`, an urgent fix made on it; the first number up; 1.0.0: [the versions](#the-versions) |
| `node scripts/version.mjs` | The version that is live, those before, what a build of ours is called |

Its builds and openings take their turns like any other (`--who=`). `--to=<address>`: another site, for a try. All of it lies in `stargate-build/release/`, beside the repository and never in it: the key,
`key.pem`; the site's address; the commit checked out, its build (some 5 GB, kept so that the next takes less), the last one made. What is new in it is what the friends' page says came in since the
release the site has ([FRIENDS_PAGE](FRIENDS_PAGE.md)); at the first, the last thirty things.

**Its changelog** (`log`, `versionsOf`; the owner, 2027-01-01: "the right part should show proper changelogs now") goes in the same list: each version that went out, by its tag, the newest first, with what
those entries say came in with it. Each is sorted by its own words (`kind`): new, smoother, or fixed. A mend made on `live`, which no entry tells of, says what its commit's `Feature:` and `Friends:` lines do.
**Words of its own for the changelog** go by hand in `changes.json`, beside the key, by a commit's id (`worded`): `false` leaves one out; `{ "kind": "new", "names": [..], "says": ".." }`, or several, say it
otherwise, or tell of a commit no card does. Nothing there changes the friends' page.

**The site must know the changelog first**: one of before 2027 refuses the list whole, and nothing is changed there.

**The shaders come ready-made** (the owner, 2027-01-01: "Yes, that'd be really great!"): `make` has the built game compile all of them, as a new player's, with the compiler it brings (`--shaders`), into the
game's folder `shaders/`, a file each, named by its text's sum: an update downloads those that changed alone. Then it opens the game as another new player's and says whether that start compiled any: a line
that begins with `WRONG` means that some are left out (they work, and are compiled at the player's as before). For DirectX 12 alone; the card's driver still does its own part on each computer.

## The versions

The owner, 2026-12-30: "We'd have two branches: the live one and the dev one", and "Versioning needs to be automatic". `scripts/version.mjs` works them out from git alone, which holds them:

- **Dev is `rust-conversion`; `live` is what the friends have**, made by the first release. Nobody works on `live` but for an urgent fix, merged back into dev after: a release of dev that lacks what is
  live, or such a fix, is refused.
- **Every version begins with an `a` until the game is finished** (the owner, 2027-01-01: "add "a" before each versions, so we can count versions to more than 1.0.0", "to differ it from actua 1.0.0"):
  a0.3.0, a1.2.7; the real 1.0.0 is above them all. The first three went out without it: their tags, lists and players' runs stay as they are, and are told with it wherever a version is read
  (`named`: `scripts/version.mjs`, `rust/launcher/src/list.rs`, `rust/overview/src/read/released.rs`).
- **A release is a tag, `game-va0.3.0`**, on its commit, dated the day it went out. Of dev, the middle number goes up; of a fix, the last one of the version it mends; the first one
  (`--big`: a0.9.0 to a1.0.0) and the finished game (`--finished`: 1.0.0) are asked for, on the owner's word.
- **Laid once the site has it whole and gives it**, and `live` moved then: a sending that failed uses up no number; one stopped between the two is told to git at the next. A try on another site
  (`--to=`) tells git nothing. Going back moves `live` back, and the version gone back to keeps its number.
- **Told beside, not compiled in**: the signed list says it (`version`; `number` only counts, for the launcher and for going back), `version.txt` beside the game and `<meta name="version">` in the page. The
  game's pause menu, its crash reports and its runs say it (`desk/src/built.rs` `version`). A build of ours is the number that comes and `-dev`, read from the tags as it starts.
- **The player picks Live or Dev in the launcher** (the owner, 2026-12-30). A dev release is any commit of dev, named `-dev` after the number that comes; it takes no number, no tag, and `live` does not move.
- **Tags and `live` stay on the owner's computer** until a push is asked for.

## What a release is

**A list and its files.** The list says its number, its version, its commit, what is new, and for each part (`page`, `game`, `launcher`) every file: its path, its size and SHA-256 once unpacked, and how it is
packed (`none`, `gzip` for the launcher, `br` for a browser) with that packed file's own size and sum. A file is kept and sent by the sum of its packed bytes: what did not change from one release to the
next is neither sent, kept nor downloaded twice.

**It is signed**, by a P-256 key (the kind Windows checks by itself) whose private half stays on the owner's computer. What is signed travels as `{ text, signature }`, the very text that was signed.
The public half is one line, `releases.pub` at the root of the repository, read by the site and built into [the launcher](../rust/docs/systems/the-launcher.md): one file, so the two never part. `node scripts/release.mjs --setup=<the site>` made both (2026-12-30), and never makes another over a key that is there. No such file, and no `RELEASES_KEY` in its
place (a server for tries): the site takes and gives no release, and the page is the one it was built with.

**No password to keep**: the site takes nothing but what a signed list names, byte for byte. So nothing is to be set in CapRover, and the plan's "sender's key" was dropped.

## How one goes out

| Asked of `/galaxy` | What it does |
|---|---|
| `PUT in/list` | A signed list, its number above every one that was current. Answers which files are lacking, and a ticket to send them with. Sent again after a cut, it goes on where it was |
| `PUT in/files/<sum>` | One file, with the ticket. Kept only if it is the very one the list names: cut, too long or changed, nothing of it stays |
| `PUT in/now` | A signed order, "now this number": the page and the launcher turn to it at the same moment, if it is whole. **The same order goes back** to one kept |
| `GET now.json` | The current list and order as they were signed, and the numbers kept: for the launcher |
| `GET files/<sum>` | A file as packed, from where a download was cut if asked so |
| `GET play` | The game's page, of the current release; admins have the same at `/tools/camera` |
| `GET` alone | The download's page, for whoever was given its address (`server/src/download.ts`, its files in `download/page/`); `launcher`: the launcher itself, unpacked, under its name; `privacy`: what the launcher sends, to whom, for how long |
| `runs` | The players' runs, of who said yes: [their page](rust-plan/17-in-the-browser/07-players-runs.md#part-3-the-site-takes-and-keeps) |
| `GET r/<number>/...` | A release's page's own files, at an address of their own, kept for good by the browser |

**Two lines of releases**: what is above is Live's; Dev's is the same under `/galaxy/dev`, kept in a folder of its own (`releases-dev`). The list and the order each say their branch, and are refused by the other's.

## What must hold

- **A release half sent is given to nobody**, and one made current is on the disk before the site says so: a stop or a power cut leaves the one before.
- **An order works once**: older than the last one, it is refused, so an old one sent again by somebody else turns nothing back.
- **Two are kept, the current one and the one before** (`KEPT`; the owner, 2026-12-30: "Make sure the website only keeps the release of before to save space"): so one can go back, and a page open while
  the release changes finds its own files still. What neither names is deleted as the release changes; only while a new one is being sent are its files there too.
- **The database's disk is never filled** (they lie beside it, in `/app/data/releases`): 1 GB at most of each branch, and none taken that would leave less than 5 GB free (the server's nightly copy of the database stops under 2).
- **A damaged release is not given**: the site then has the page it was built with, or none.
- **Open to whoever has the address**, no account, no cookie; no search engine keeps it, and nothing public on the site names it, `/legal` neither (the owner, 2026-12-30: "don't reference it ofc"; `download.test.ts`).
- **The private key lost, no launcher already given will take another release**: a copy of it belongs somewhere safe, off this computer.
