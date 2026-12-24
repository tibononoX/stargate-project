# 23, part 2: the layouts, compared for us

Part of [playing together](../23-playing-together.md). Who holds the truth, and by which road the messages go. Marks: **[R]** a page read on 2026-12-24, named in [part 6](06-how-others-do-it.md);
**[C]** our code; [S] a search's summary; [M] a guess. Prices are those the pages gave that day, in US dollars.

**What we ask of it**: two players or more, all the game offers, each shown to the others; the desktop program **and** the page in a browser, together; no fighting and no score today, so a cheat
harms nobody but the evening; a small server shared with another site.

## The seven layouts

| | Layout | A month | Work | Delay to the others | Players | A cheat can | When someone leaves | Home routers | Desktop and browser together |
|---|---|---|---|---|---|---|---|---|---|
| A | **Each player's word, passed on by our server**, which also holds what can only be one: gates, seats, doors | Nothing new: the site's server is there; some 3 GB of traffic for four players two hours a day ([part 5](05-the-limits.md)) | The least | Two legs and a wait: 150 to 250 ms [M] | 2 to 16 a world before it needs thought | Lie about his own place and speed | Nothing: he is gone from the others' view. The server gone: each plays on alone | No trouble: every player calls out, as to any site | **Yes**, by one road |
| B | **A server that runs the rules** for everyone | A machine of its own: it must hold each world's land and run 120 beats a second for each player | The most: the land and all of play on the server, the players' own moves guessed ahead and put right | One leg for oneself, hidden by guessing; the others as A | As many as the machine bears | Nothing | As A | As A | Yes |
| C | **One player hosts**, the others join him | Nothing for play; a small server to meet through, and a relay for those who cannot reach him | Much: the host's game holds the truth; the browser cannot be called, so the road is WebRTC | One leg when direct | 2 to 8 | The host: anything | **The host gone: all stop**, or his part is handed on, which is work | **Trouble**: see below | Only by WebRTC on both, a heavy dependency |
| D | **Everyone to everyone**, each sending his own | As C | As C, and more roads to keep | One leg | 2 to 6: the roads grow as the square | As A | Nothing | As C, for every pair | As C |
| E | **The same game on every machine, only the asks sent** (lockstep, or rollback) | As C | Not possible for us as we are: see below | None felt, with rollback | 2 to 4 [R: Fiedler] | Nothing but see more than he should | All wait for the slowest | As C | Only if a browser and a desktop work out every beat to the same bit |
| F | **A program anyone can run** as the server, at home or rented | The player's own | A's relay as a program of its own, some days more | As A | As A | As A | As A; whoever runs it must open a port or rent a machine | Trouble for who runs it at home | Yes for a desktop; a page of our site may call only our site, as it is set today [C] |
| G | **A bought service** | See below | Their kit learnt and kept up; two roads if the browser is left out | As A or C | As bought | As A | As A | Solved by them | **Steam and Epic: no browser.** Others: yes |

### Why not the others

- **C and D, a player's own machine as the meeting place.** A browser cannot be called from outside; the only road between two players that works in one is WebRTC, which needs a server to
  introduce them, another to tell each its outward address, and a relay for the pairs that cannot reach each other, a last resort since it carries everything [R: MDN]. How many pairs fail is put at
  about one in ten by one author's own estimate, and nearly all where both routers are of the strict kind [R: Tailscale]; some networks let no such traffic out at all. A relay is then rented by the
  gigabyte, and **each player's home address is shown to the others**. In Rust the two libraries are one in an early version of a rewrite and one that has no relay and little trial between players
  [R: their own pages]. All that to save one leg of delay in a game with nothing to aim at.
- **E, only the asks sent.** It needs every machine to hold the same world at the same beat. Ours cannot: players are on different worlds, each world loads in its own time (seconds on a desktop,
  over a minute on a first visit in a browser [D]), the game's state is not a value that can be kept and put back (part 1, promise 6),
  and play's own sums have never been held to the bit between a desktop and a browser. Fiedler recommends it for two to four players, and names what breaks it: compilers, systems, instruction sets [R].
- **B, the rules on the server.** It is what a game needs once players can harm one another. It would put the land's making (10 ms a tile and a core, hoped for) and a beat for each player on a machine
  shared with another site. **Not now; it is where A grows to** if fighting or anything won ever comes.
- **G, bought.** Steam's relay is free and hides addresses, for games on Steam, with nothing for a browser on its pages [R]; a place on Steam costs $100 once. Photon: free to 20 at once for
  development, then $8 a month to 200 [R]; a kit of theirs to learn, and none in Rust [M]. Cloudflare's rooms would do what our server does, at $5 a month and little more [R], on someone else's
  machines, with our players' accounts to carry across. A machine of our own elsewhere: from $2.19 a month and $0.02 a gigabyte [R: Fly.io]. **None gives what A lacks; one of them is where A moves if
  our server may not carry it.**
- **F, anyone's server.** Worth having later for those who want to play with no site: A's relay knows nothing of the land, so it can be a small program of its own. Not first.

## Recommended: A, the site's own server, as the 2D game does

**Chosen by the owner on 2026-12-24**: "Our own server works for me".

- **Each player's machine has the last word on its own body, and on the jumper it pilots.** It tells the server where they are, some 20 times a second.
- **The server passes it on** to those in the same world, and **has the last word on what can only be one**: each gate and its DHD (it runs them already, by the very rule the Rust game carries), who
  holds which seat, a ramp, a door, a jumper's power, and who holds each jumper. It checks each message's size and rate, and passes movement on unread: no speed is checked in this plan
  ([part 5](05-the-limits.md), 7).
- **The others are shown a little late and smoothly**, by the same body rules ([part 4](04-what-is-shared.md)).
- It is the first shape written on 2026-12-17 ([the living parts](../04-the-living-parts.md)), and what the code found since agrees with it.

**What it costs in feel**: another player is seen where he was some 150 to 250 ms ago. Walking together, nobody can tell. Two jumpers flying side by side would each see the other hundreds of metres
behind: mended by showing ships where they are now, from their speed ([part 4](04-what-is-shared.md)).

**What it cannot do**: stop a player who lies about his own place. Nothing in the game today is lost or won by it.

## What would change my mind

| If | Then |
|---|---|
| The server may not carry the traffic or the risk beside the other site | The same relay on a small machine of its own, a few dollars a month. No other change |
| Players can harm one another, or anything is won | B: the server runs the rules, the land with it |
| The game goes on Steam | Steam's relay for the desktop, beside ours for the browser |
| Stalls are seen on poor lines, measured | A second road beside the first, that loses a message rather than wait for it ([part 3](03-what-carries-the-messages.md)) |
| More than some 16 in one world | Each told only of those near; then the second road |
| Many players far from the server (another continent) | A relay near them: a bought one becomes worth its price |
