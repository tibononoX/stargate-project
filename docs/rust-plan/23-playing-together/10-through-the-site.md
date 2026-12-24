# 23, part 10: through the site

Part of [playing together](../23-playing-together.md), its [plan](08-the-plan.md). **Agreed by the owner on 2026-12-24; nothing of it is in the game or on the server.** The phase that puts a
desktop program and a page together from anywhere. The owner chose the site's own server ("Our own server works for me") and who meets whom: "for now no limit, just needs to be admin to access
it, so it means the game will need a login (for multiplayer only, optional)". Each of TG6, TG8 and TG9 opens by asking the owner for a dependency. Paths from `rust/` unless they start with
`server/` or `web/`. Marks as in the other parts; [M] is a guess.

## Its steps

| Step | Its name, and what the players then see | Leans on | Hours |
|---|---|---|---|
| TG6 | **The server's path.** Nothing yet: the server's path, tried by its own tests | TG4's messages. **Asks**: `ws` | 10 to 14 |
| TG7 | **The program signed in.** The program asks to be signed in, once, the day playing together is turned on: the site's page opens in the player's browser, he says yes there | TG6. **Asks**: one more part of the `windows` crate | 10 to 16 |
| TG8 | **The desktop's line.** Two desktop programs, on two machines, through a server run at home | TG5, TG7. **Asks**: `tungstenite`, a secure line | 4 to 6 |
| TG9 | **The page's line.** A desktop program and a page of the site, on one world, see each other | TG8; the browser version's steps on its threads merged. **Asks**: four parts of `web-sys`; a push to `rebuild` | 4 to 6 |
| TG10 | **One clock, one land.** The same hour on every machine; a program too old is told so | TG9 | 5 to 8 |

## The server's side

A folder of its own, `server/src/together/`, one line of `server/src/index.ts` after `attachRealtime` and one of `server/src/app.ts`. **Nothing in `server/src/realtime/` is changed**, and the 2D
game's socket goes on as it is. No table is added; one column is, by an appended migration (TG7).

### The server's path (TG6)

- **Makes**, in `server/src/together/`:
  - `path.ts`: `attachTogether(http, deps)`, which takes the upgrades of one address, `/together`, and no other. socket.io listens for upgrades on the same server: a test shows both answering
    side by side. A page is taken only from the site's own origin; a program, which sends none, is taken. **Who it is** is read as the site reads it, by `auth/sessions.ts` `sessionUser`, used
    as it is: a page sends the site's own session, the program the one TG7 gives it. **Only an admin is let in** (`access.ts` `isAdmin`, read at each joining, never kept from the last time).
    An account made no admin while it plays is put out at once, and one whose sessions end too: by the two calls `index.ts` already makes for the 2D game (`onAccountChanged`, `onSignedOut`).
  - `lists.ts`: **no groups and no word**: a list for each world, the same for the whole server. Whoever is let in and is on a world is in its list, and meets all the others there. Who leaves, or
    says nothing for 30 s, is taken out and the others told. The name shown is the account's.
  - `relay.ts`: movement is **gathered, unread**. The server keeps the last move told by each player of a list, of which it reads the first byte and the length and no more, and every 50 ms
    sends each player one message holding the others' latest, each with its sender's number. A move that a newer one overtook is never sent. An ask (a gate's key, a seat) and its answer go at
    once. It holds no land and works nothing out.
  - `limits.ts`: every figure in one place, each with its test. **The owner's "no limit" is who may meet whom; these are the server's own safety.** Proposed: 64 lines in all and 16 in one world's
    list, past which one plays on alone and is told why; a message of 256 bytes at the most; 30 moves a second a player and 10 asks, by `realtime/rateLimit.ts` `TokenBucket`, imported as it
    is. A message too long or of no known kind closes that line. A player whose line is slow is sent fewer moves, never a queue that grows.
  - `time.ts`: the server's time, answered to who asks (TG10).
- **Touches**: `server/src/config.ts` and `.env.example`: `TOGETHER`, off unless set, and `TOGETHER_MOST`; with it off the address answers as any unknown one. `server/src/index.ts`: one line.
  `server/package.json`: `ws` named. It is in the lock file already, as socket.io's own (`package-lock.json`, 8.x [C]): **named, not new, and still the owner's to allow.**
- **Test**, all in the server's own tests, with made-up players and a made-up clock: two admins in a list each get the other's moves, a third on another world gets none; an account that is no
  admin, or no account at all, is refused; an admin made a plain account by the test is put out within a second; one over the most is told so; a flood of moves is thinned and the 2D game's
  socket still answers during it; a wrong first byte, a message too long, a page from another origin: closed; versions or sums that differ: told, and not listed together; with the setting off,
  nothing answers. The bytes are those of `net`'s own tests' file (TG3), read here.
- **Budget**: out of the server, 13 kB a second for four in a list and 46 for eight ([part 4](04-what-is-shared.md)). Its work: one message to each player 20 times a second, 160 sends a second
  for eight. A copy of each move sent at once to each other player would be 1,120 sends, and with what a line adds to each some 25 kB a second for four and 119 for eight. **What gathering
  costs**: a move waits at the server up to 50 ms, 25 on average, added to how late the others are seen. One timer of 50 ms while a list holds two or more, one for those gone silent.
  Measured ahead on a desktop's processor: some 1 % of one core for eight in a world ([part 5](05-the-limits.md), 5).
- **Not in it**: gates (TG12), ships and seats (TG14, TG16), any check of a place told against what a walker can do, anything kept on disk beyond the site's own sessions.

### The program signed in (TG7)

Three ways were held against one another.

| Way | For | Against |
|---|---|---|
| **The site's page says yes** (chosen) | No password is ever typed in the game. The site's sign-in is used whole, with its recovery and whatever it gains later. Nothing new to keep but a session, which the site already knows how to end | A page to add to the site, and a code to compare. Someone could send a player a link to approve a program that is not his: the page shows the code the game shows, and says so |
| Name and password typed in the game | Less on the server: its sign-in route as it is | A password field in the game, the site's password typed into a program, and every later change to signing in made twice |
| A key copied by hand from the site | Least on the server | Clumsy, and a key in the clipboard |

- **How it goes**: playing together turned on with no sign-in kept, the program opens its line unsigned and is sent a code of eight letters, good for five minutes and for once. It shows the code
  and opens the player's own browser at the site's page for it, the code after the `#` so that no server writes it down (`std::process::Command`; nothing but our own address and our own
  letters in it). The page, for an account signed in there, asks: let the game on this computer play as this account, with the code to compare; no code in the address, it asks for it. On his
  yes the server makes a session for that account and sends its key down the waiting line, once.
- **Makes**, on the server: `server/src/together/link.ts`: the codes waiting, in memory; the route the page calls, held to 5 tries a minute an account and an address
  (`express-rate-limit`, as `api/router.ts`'s own routes are), mounted by one line of `server/src/app.ts`. The session is a row of the site's own table, made by its repository as `startSession`
  makes one: its key's sum alone is kept, and it lasts as long as any (`SESSION_DAYS`, 30 days). `server/src/db/migrations.ts`: version 9, appended: a column of `sessions` saying what a session
  was made for, so that the site can tell a program's from a browser's. On the site: `web/src/pages/LinkPage.tsx`, its route, its tests: the yes, and the programs signed in, each with its day
  and a way to end it.
- **How it ends**: signed out in the game; ended from that page of the site; after its 30 days; and with every session of the account when its password is set anew by the emailed link, as today
  (`api/router.ts`, `/auth/reset`). Signing out of the site in one browser ends that browser's alone, as today. A line whose session ended is closed at once.
- **Makes**, in the game: `desk/src/together/signed.rs`: the key kept in Windows' own store for passwords, by the `windows` crate the program already has (one more of its parts) [M: which of
  its two calls serves a program that is not packaged is to be tried]; **never in a plain file**, never in a report or a log. Signing out in the game ends the session on the server and takes the
  key out of the store. The program sends its key as a page sends its session, so `path.ts` reads both alike.
- **Alone, the game never asks, and never opens a line.**
- **Test**: the server's tests: a code used twice, a code too old, a code tried too often, an account that is no admin: each refused; the key is sent once and only to the line that asked. Then
  one driven copy against the server at home: playing together turned on, the code read off `screen`, the page approved in the builder's own browser, `here` names the account; the program closed
  and opened: no code asked. Ended from the site's page: the copy is put out within a second, and asks again.
- **/legal**: what the program keeps on the computer (its key, in Windows' store) and what the server keeps (a session, as for a browser); the name shown to the other players is the account's.
- **Budget**: a few messages, once.
- **Not in it**: the menu's page for it (TG26: an option and an order turn it on here); a program on anything but Windows.

## The lines

### The desktop's line (TG8)

- **Asks**: `tungstenite` (MIT or Apache 2.0, no runtime of its own) and a secure line for it. Proposed: its `native-tls` feature, which on Windows uses the system's own and its certificates,
  with nothing in C to compile; else `rustls` with `ring`. For a computer only (`[target.'cfg(not(target_arch = "wasm32"))'.dependencies]` of `desk/Cargo.toml`).
- **Makes**: `desk/src/together/wire.rs`: one thread, which reads with a short wait and writes what the frame left for it, through two channels; behind `net`'s `Line`. Cut off, it tries
  again after 1, 2, 4 and up to 30 s, and the others are shown gone meanwhile. Options: `--together=<address>`, on with the sign-in TG7 kept.
- **Test**: the site's server run at home with `TOGETHER=1` and two admins' accounts of the test's own; two driven copies through it, TG4's orders again, then with `line 150 50 5%`; the server
  stopped and started: both are back in the list within 30 s.
- **Budget**: 2 kB a second up a player; a frame: emptying a channel.
- **Not in it**: where a player turns it on (TG26: options only, here); the page.

### The page's line (TG9)

- **Asks**: `WebSocket`, `MessageEvent`, `BinaryType` and `CloseEvent` added to `web-sys`'s parts in `desk/Cargo.toml` (it has nine today).
- **Makes**: `desk/src/together/paged.rs`, for a page only: the browser's own WebSocket to the page's own address (`Location`, a part it already has), what comes kept for the frame; behind `Line`.
  The page is the site's, so its player is whoever is signed in there: nothing to ask.
- **To check first**: the page's rule is `connect-src 'self'` (`server/src/app.ts` `CSP`). Chromium takes a secure socket to the page's own address as its own [M]; the test says.
- **Test**: the server at home serving the page; a driven page (`desk/src/driven/in_a_page.rs`) and a driven desktop copy: TG4's orders, each seeing the other. Then, on the owner's word, a push
  to `rebuild`: a desktop program at home and the test site's page.
- **Who can be there**: the game's page is among the tools (`GALAXY_PATH`), for admins alone, which is what the owner chose for playing together too.
- **Budget**: as the desktop's.
- **Not in it**: a second road for loose messages ([part 3](03-what-carries-the-messages.md)): only if TG27's figures ask.

## One clock, one land (TG10)

- **Touches**: `desk/src/clocked.rs`. `now_ms()` reads the computer's clock, and `starts` and `goes_on` take the world's moment from it. Together, they take the server's: asked five times on
  joining, the answer with the shortest way there and back kept, asked again every five minutes, a change eased over some seconds. **Together only at the real moment**: a copy opened at another
  pace or a moment picked (`Pace`, `--now`, `Flown::later`, the order `hour`) is told why it cannot join.
- **Makes**: the refusal shown: a line on the screen when the server says that version or land differ ("this program is older than the site's"), by [the interface's rules](../../UI_STYLE.md).
  An order, `land 100000`: the height of the land at so many places spread over the whole world one is on, by the processor's own rule and with no card, their bits summed to sixteen figures;
  and before them the map's own facts (the world's orbit, its seasons' moments, its climate at so many cells), summed the same way.
- **Test**: two copies whose computers' clocks are set apart by the test's own offset (never the machine's clock itself): `here all` gives the same world's moment within 50 ms. **The land,
  tried for the first time across machines**: `land 100000` on world 3000 and on two more, one at least with an oval orbit, in a desktop copy and in a driven page: the same figures, for the
  facts and for the heights. The leak known in the orbits' sums ([part 1](01-what-holds-today.md), promise 3) is mended by its ticket first. If they differ, the first place that does is found
  and the fault is the land's rules', mended there before any later step.
- **Budget**: five messages on joining, one every five minutes.
- **Not in it**: the weather, which follows the moment by itself; a time sped up for several.

## What the next phase needs from this one

- A way for the server to send a text to one list (the gates' states are the server's own JSON, as the 2D game's).
- The server's time on every machine: the gate's moments are the server's.
- Each player's number and account, the same on every machine: a ship is its player's (TG14).
