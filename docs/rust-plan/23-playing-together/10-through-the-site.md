# 23, part 10: through the site

Part of [playing together](../23-playing-together.md), its [plan](08-the-plan.md). **Proposed on 2026-12-24; not agreed, nothing of it is in the game or on the server.** The phase that puts a
desktop program and a page together from anywhere. It is written for the owner's choices 1, 2 and 4 as recommended: the site's own server, a group that shares a word, in the site's own program.
Each of TG6, TG7 and TG8 begins by asking the owner for a dependency. Paths from `rust/` unless they begin with `server/` or `web/`. Marks as in the other parts; [M] is a guess.

| Step | What the players then see | Leans on | Hours |
|---|---|---|---|
| TG6 | Nothing yet: the server's path, tried by its own tests | TG4's messages. **Asks**: `ws` | 10 to 14 |
| TG7 | Two desktop programs, on two machines, through a server run at home | TG5, TG6. **Asks**: `tungstenite`, a secure line | 4 to 6 |
| TG8 | A desktop program and a page of the site, on one world, see each other | TG7; the browser version's steps in hand merged. **Asks**: four parts of `web-sys`; a push to `rebuild` | 4 to 6 |
| TG9 | The same hour on every machine; a program too old is told so | TG8 | 5 to 8 |

## The server's side

A folder of its own, `server/src/together/`, and one line of `server/src/index.ts` after `attachRealtime`. **Nothing in `server/src/realtime/` is changed**, and the 2D game's socket goes on as it is.

### The path (TG6)

- **Makes**, in `server/src/together/`:
  - `path.ts`: `attachTogether(http, deps)`, which takes the upgrades of one address, `/together`, and no other. socket.io listens for upgrades on the same server: a test shows both answering
    side by side. A page is taken only from the site's own origin; a program, which sends none, is taken. A page's player is the account signed in (`auth/sessions.ts` `sessionUser`, used as it
    is); a program's gives a name, held to what a guest's may be.
  - `lists.ts`: a group, found by the word its players share, and in it a list for each world. Who is in a list is told to it; who leaves, or says nothing for 30 s, is taken out and the others told.
  - `relay.ts`: movement is **gathered, unread**. The server keeps the last move told by each player of a list, of which it reads the first byte and the length and no more, and every 50 ms
    sends each player one message holding the others' latest, each with its sender's number. A move that a newer one overtook is never sent. An ask (a gate's key, a seat) and its answer go at
    once. It holds no land and works nothing out.
  - `limits.ts`: every figure in one place, each with its test. Proposed: 64 lines in all, 16 groups, 8 players a group (TG3's figure may move it); a message of 256 bytes at the most; 30 moves a
    second a player and 10 asks, by `realtime/rateLimit.ts` `TokenBucket`, imported as it is; 5 tries of a word a minute from one address. A message too long or of no known kind closes that line.
    A player whose line is slow is sent fewer moves, never a queue that grows.
  - `time.ts`: the server's time, answered to who asks (TG9).
- **Touches**: `server/src/config.ts` and `.env.example`: `TOGETHER`, off unless set, and `TOGETHER_MOST`; with it off the address answers as any unknown one. `server/src/index.ts`: one line.
  `server/package.json`: `ws` named. It is in the lock file already, as socket.io's own (`package-lock.json`, 8.x [C]): **named, not new, and still the owner's to allow.**
- **Test**, all in the server's own tests, with made-up players and a made-up clock: two in a list each get the other's moves, a third in another world or another group gets none; one over
  the most is refused; a flood of moves is thinned and the 2D game's socket still answers during it; a wrong first byte, a message too long, a page from another origin: closed; versions or sums
  that differ: told, and not listed together; with the setting off, nothing answers. The bytes are those of `net`'s own tests' file (TG3), read here.
- **Budget**: out of the server, 13 kB a second for four in a list and 46 for eight ([part 4](04-what-is-shared.md)). Its work: one message to each player 20 times a
  second, 160 sends a second for eight. A copy of each move sent at once to each other player would be 1,120 sends, and with what a line adds to each some 25 kB a second for four and 119 for
  eight. **What gathering costs**: a move waits at the server up to 50 ms, 25 on average, added to how late the others are seen. One timer of 50 ms while a list holds two or more, one for
  those gone silent.
- **Not in it**: gates (TG11), seats (TG14), any check of a place told against what a walker can do, anything kept on disk or in the database, any migration.

### Its privacy and its words

- The group's word is sent on the secure line, held in memory as a sum of it, written in no log.
- No player's address is told to another. The server sees them as it does today.
- **/legal** (`web/src/pages/LegalPage.tsx`) says, in the change that first puts it on the test site (TG8): where one is in a world of the 3D game, sent to the server and to the players of
  one's group there, kept nowhere; the name shown.

## The lines

### The desktop's line (TG7)

- **Asks**: `tungstenite` (MIT or Apache 2.0, no runtime of its own) and a secure line for it. Proposed: its `native-tls` feature, which on Windows uses the system's own and its certificates,
  with nothing in C to build; else `rustls` with `ring`. For a computer only (`[target.'cfg(not(target_arch = "wasm32"))'.dependencies]` of `desk/Cargo.toml`).
- **Makes**: `desk/src/together/wire.rs`: one thread, which reads with a short wait and writes what the frame left for it, through two channels; behind `net`'s `Line`. Cut off, it tries
  again after 1, 2, 4 and up to 30 s, and the others are shown gone meanwhile. Options: `--together=<address>`, `--word=<the group's>`, `--name=<shown>`.
- **Test**: the site's server run on the builder's own machine with `TOGETHER=1`; two driven copies through it, TG4's orders again, then with `line 150 50 5%`; the server stopped and started:
  both are back in the list within 30 s.
- **Budget**: 2 kB a second up a player; a frame: emptying a channel.
- **Not in it**: where a player types the address and the word (TG23: options only, here); the page.

### The page's line (TG8)

- **Asks**: `WebSocket`, `MessageEvent`, `BinaryType` and `CloseEvent` added to `web-sys`'s parts in `desk/Cargo.toml` (it has nine today).
- **Makes**: `desk/src/together/paged.rs`, for a page only: the browser's own WebSocket to the page's own address (`Location`, a part it already has), what comes kept for the frame; behind `Line`.
- **To check first**: the page's rule is `connect-src 'self'` (`server/src/app.ts` `CSP`). Chromium takes a secure socket to the page's own address as its own [M]; the test says.
- **Test**: the server at home serving the page as it is built; a driven page (`desk/src/driven/in_a_page.rs`) and a driven desktop copy: TG4's orders, each seeing the other. Then, on the owner's
  word, a push to `rebuild`: a desktop program at home and the test site's page.
- **Who can be there**: the game's page is among the tools (`GALAXY_PATH`), so on the site its side is the owner and the admins, until that page is opened to players, which is the browser
  version's to say and not this plan's.
- **Budget**: as the desktop's.
- **Not in it**: a second road for loose messages ([part 3](03-what-carries-the-messages.md)): only if TG24's figures ask.

## One clock, one land (TG9)

- **Touches**: `desk/src/clocked.rs`. `now_ms()` reads the computer's clock, and `starts` and `goes_on` take the world's moment from it. Together, they take the server's: asked five times on
  joining, the answer with the shortest way there and back kept, asked again every five minutes, a change eased over some seconds. **Together only at the real moment**: a copy opened at another
  pace or a moment picked (`Pace`, `--now`, `Flown::later`, the order `hour`) is told why it cannot join.
- **Makes**: the refusal shown: a line on the screen when the server says that version or land differ ("this program is older than the site's"), by [the interface's rules](../../UI_STYLE.md). An
  order, `land 100000`: the height of the land at so many places spread over the whole world one is on, by the processor's own rule and with no card, their bits summed to sixteen figures; and before
  them the map's own facts (the world's orbit, its seasons' moments, its climate at so many cells), summed the same way.
- **Test**: two copies whose computers' clocks are set apart by the test's own offset (never the machine's clock itself): `here all` gives the same world's moment within 50 ms. **The land, tried for
  the first time across machines**: `land 100000` on world 3000 and on two more, one at least with an oval orbit, in a desktop copy and in a driven page: the same figures, for the facts and for the
  heights. The leak known in the orbits' sums ([part 1](01-what-holds-today.md), promise 3) is mended by its ticket first. If they differ, the first place that does is found and the fault is the
  land's rules', mended there before any later step.
- **Budget**: five messages on joining, one every five minutes.
- **Not in it**: the weather, which follows the moment by itself; a time sped up for a group.

## What the next phase needs from this one

- A way for the server to send a text to one list (the gates' states are the server's own JSON, as the 2D game's).
- The server's time on every machine: the gate's moments are the server's.
- The figures of an evening at home: bytes a second in and out a player, read off `here all`.
