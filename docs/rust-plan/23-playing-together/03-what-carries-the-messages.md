# 23, part 3: what carries the messages

Part of [playing together](../23-playing-together.md). The roads a message can take between a desktop program in Rust, a page in Chromium (the same Rust, as WebAssembly) and a server. Marks: **[R]** a
page read on 2026-12-24 ([part 6](06-how-others-do-it.md), sources); **[C]** our code; [M] a guess. **No dependency is added without the owner**: what would be asked for is listed at the foot.

## The four roads

| Road | What it is | In a browser | In Rust on a desktop | On our server | Loses a late message rather than wait? |
|---|---|---|---|---|---|
| **WebSocket** | One line to a server, every message whole and in order, over the web's own port | Everywhere, since 2015 [R: MDN] | A small library, no other machinery needed | The site has one already, under socket.io | **No**: one lost packet holds all behind it |
| **WebTransport** | To a server, over HTTP/3: streams in order, and loose messages that may be lost | In all the latest browsers since March 2026 only; a secure page only [R: MDN] | Libraries that say of themselves they are not ready for production [R] | A second listener, on UDP: not there, and not known to pass our host's front door [M] | Yes |
| **WebRTC data channels** | Between two players, or to a server; may be set to lose and not wait | Everywhere, since 2020 [R: MDN] | One library in an early version of its rewrite; one with no relay [R] | A meeting point, and a relay for who cannot connect | Yes |
| **Plain UDP or QUIC** | The games' usual road | **Not from a page** | Good libraries | A port of its own | Yes |

**WebSocket first.** It is the one road both programs have, to the one server we have, through every router and the site's own rule for connections.

## What waiting for a lost packet costs

- Over a line that keeps order, a lost packet holds all that follows until it is sent again: at a ping of 125 ms, at least some 200 ms, 500 and more in bad cases; lines lose 1 to 5 % as a rule
  [R: Fiedler, "UDP vs. TCP", 2008]. He calls such a line the worst choice for an action game.
- **For us it is a stall of a fifth of a second now and then, in what the others are seen doing**, never in one's own moving: each player moves himself. The others are shown some 100 to 150 ms late
  anyway ([part 4](04-what-is-shared.md)), which hides the short ones; a long one shows as a player who stops and then catches up.
- A message of where someone is is worth nothing once a newer one is there: the reader keeps the newest and drops the rest, so a stall never becomes a growing delay.
- **To be measured, not argued**: the test line of [the steps](07-steps-and-choices.md) can lose and delay as a poor line does. If what it shows is not acceptable, the second road is WebTransport's
  loose messages, for places alone, beside the first.

## On the server

Three ways to give the Rust game its path, "a second path for 3D, WebSocket, small binary messages with a version" ([the living parts](../04-the-living-parts.md)):

| | Way | For | Against |
|---|---|---|---|
| 1 | **A plain WebSocket of its own** on the site's server, at an address of its own, our own bytes | The same few hundred lines in both programs; nothing of socket.io's wrapping; the 2D game's path untouched | One library named for the server, which socket.io already brings with it [M: not looked at in the lock file] |
| 2 | socket.io, as the 2D game | Nothing new on the server; it has messages that may be dropped when the line is not ready [R] | The Rust game would need socket.io's own language: a library for the desktop (its page speaks of no browser [R]) and another way in the page. Two clients to keep |
| 3 | A relay as a program of its own, in Rust | Could be run by anyone later; shares the messages' code with the game | Another program to serve, to watch and to keep from harming the site |

**Recommended: 1 now, written so that 3 is the same messages.** The gate's states can go as the text the server already sends: the Rust game's `GateState` is written to read it [C: `rules/src/gate.rs`,
the names in the server's own spelling; **not tried against a real message**].

**Who a desktop player is**: a page has the site's cookie; `desk.exe` has no account and no way to sign in. The steps on one machine need none. The owner, on 2026-12-24: only a signed-in admin
plays together, so the program is signed in before its line is made: by the site's page, opened in the player's own browser, with no password typed in the game
([part 10](10-through-the-site.md), TG7, with the other ways it was held against).

## In the game

- **A crate `net`**, as planned: the messages and their packing as plain bytes written by hand, as a beat's asks already are (`sim::beat::written`); **the connection behind a trait**, with three
  makers: one for tests that delays and loses as told and needs no network at all; the desktop's; the page's.
- **Never in the frame**: a frame "waits for nothing" (`docs/MAP.md`, law 3). The desktop's line lives on a thread of its own and hands messages over as the sound's thread takes its orders; the page's
  is the browser's own, which calls back.
- **A version in the first message, and the sum of the land's rules**: two builds whose land differs must not meet ([part 5](05-the-limits.md)).

## The Rust libraries looked at

Licences and states are as their own pages say [R]; none was tried.

| Library | What | Licence | Desktop | Page | State by its own page |
|---|---|---|---|---|---|
| `tungstenite` | WebSocket, plain and blocking | MIT or Apache-2.0 | Yes; needs no tokio | Not said | Calls itself a bare base; passes the protocol's test suite |
| `tokio-tungstenite` | The same on tokio | MIT | Yes | Not said | Named by the first as the production choice; a warning about one of its secure-line settings |
| `rustls` | The secure line | Apache-2.0, MIT or ISC | Yes; needs a maker of ciphers (`ring` or `aws-lc-rs`) | Not said | In wide use [M] |
| `quinn` | QUIC | MIT or Apache-2.0 | Yes; on tokio | No | Over 30 releases since 2018 |
| `wtransport` | WebTransport | MIT or Apache-2.0 | Yes; on tokio | A page talks to it by the browser's own | Says it is not yet fit for production |
| `web-transport` | WebTransport, both sides | MIT or Apache-2.0 | Yes | Yes, over the browser's own | Not said; moved to another owner's name |
| `webrtc` | WebRTC | MIT or Apache-2.0 | Yes | No | The recommended line is an alpha of a rewrite |
| `str0m` | WebRTC with no threads of its own | MIT (its page says two things) | Yes | No | Used as a server; little tried between players; **no relay** |
| `matchbox` | Players to players by WebRTC, with its meeting server | MIT or Apache-2.0 | Yes | Yes | Used in small games; says nothing of setting a relay |
| `renet`, `naia`, `lightyear` | Whole kits: channels, copies of things kept alike | MIT or Apache-2.0 | Yes | `naia` and `lightyear` yes | Alive; `lightyear` is for the Bevy engine |
| `ggrs` | Rollback between players | MIT or Apache-2.0 | Yes | With `matchbox` | Says it is nearly settled; its demos are for two and four |
| `rust-socketio` | socket.io's language | MIT | Yes | Not said | Its tokio side still a trial |

**The kits are not for us**: each wants to own the list of things and how they are copied, which our game does by plain values in its own lists; and what we send is small enough to write by hand.

## What would be asked of the owner

Nothing until the step that needs it; the first two steps need none.

1. **`tungstenite`**, for the desktop's line. It brings a handful of small crates [M: not counted].
2. **A secure line for it**: `rustls` with `ring`, or the system's own (`native-tls`, fewer crates on Windows). To be chosen by what each adds to the build, counted then.
3. **More of `web-sys`**, a crate the game already has: its `WebSocket`, `MessageEvent`, `BinaryType` and `CloseEvent` parts. No new crate.
4. **On the server, `ws`** named among its own, if a look shows it is not enough to have it through socket.io.
5. Later, only if measured: `web-transport` or `wtransport`, and what the server needs for HTTP/3.
