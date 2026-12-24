# 23, part 6: how others do it, and the sources

Part of [playing together](../23-playing-together.md). Facts from the makers first; where only players or a wiki speak, it is said. Marks: **[R]** a page read on 2026-12-24, whole unless said;
**[S]** a search's summary, the page not opened; [M] from memory, a guess. **Little that the makers of the games nearest ours have written was reached**: see the foot.

## The write-ups

| Who | What they say | For us |
|---|---|---|
| **Gambetta**, "Fast-Paced Multiplayer", four parts [R] | A server that alone decides is safe and slow to answer: a round trip before one's own move shows. So the player's machine applies his move at once and numbers it; the server answers with the last number it took and where he is; the machine sets that and plays again what is not yet answered. **Others are shown in the past**: with ten states a second, 100 ms back, between the last two known. Carrying a thing forward by its speed suits cars and ships and is useless for who stops and turns at once | Our walkers in the past, our ships carried forward. We need no guessing ahead and putting right: each machine decides its own |
| **Fiedler**, "Snapshot Interpolation", 2014 [R] | Hold the others back by three sending intervals: 300 ms at ten a second (350 with a line's unevenness), 150 at thirty, 85 at sixty. Between two states, a curve that uses their speeds takes the kinks out of ten a second. Carried forward, things hold for 50 to 250 ms when they move nearly straight. Tried with 5 % of packets lost | At twenty a second: 150 ms by his rule; we propose 100 to 150 and the curve |
| **Fiedler**, "Snapshot Compression", 2015 [R] | A turn in 29 bits (the three smallest of its four numbers, 9 bits each), a place to 2 mm in 50 bits, a body in 10 bytes; only what changed since a state the other is known to have: 900 bodies in 256 kbit/s | The sizes of [part 4](04-what-is-shared.md) are loose beside his; his ways are there when numbers grow |
| **Fiedler**, "State Synchronization", 2015 [R] | Send the most pressing things first: each thing gathers urgency until it is sent. What differs on arrival is set at once in the rules and eased out in what is drawn | The easing we use for ships |
| **Fiedler**, "Deterministic Lockstep", 2014 [R] | Only the asks are sent, so a million things cost what one does; every machine must work out every beat to the same bit, which compilers, systems and instruction sets break; for two to four players. Over a line that keeps order, 1 % lost at 100 ms gives a hitch every few seconds | Why layout E is not ours |
| **Fiedler**, "UDP vs. TCP", 2008 [R] | A lost packet on a line that keeps order holds all behind it: at least some 200 ms at a ping of 125; lines lose 1 to 5 % | The price of our first road, in [part 3](03-what-carries-the-messages.md) |
| **Fiedler**, "Networked Physics in Virtual Reality", 2018 [R] | Four players, no deciding server: who touches a thing takes it over; **who holds it owns it and nobody can take it until he lets go**; ownership beats touching. All goes through one of them. Up to 60 states a second, under 256 kbit/s a player. Fit, he says, only for players who work together | Our rule for the pilot's seat, and for things carried the day there are some. His warning is ours: for friends, not for rivals |

## The games

| Game | How it plays together | Who says | For us |
|---|---|---|---|
| **No Man's Sky** | Four together at first (2018); since 2019 sixteen in its meeting place, and elsewhere up to 8 on consoles and 32 on a computer. Other players shown whole; **day and night worked out alike for all players, not sent** | Hello Games' own notes [R]. Who decides what, and what happens when one leaves: not said | A made world shared by working it out alike, not by sending it: our way for the sky and the weather |
| **Star Citizen** | A ship and its inside are a zone with its own frame, and its physics are worked out apart for each ship. Places in 64 bits for the size of a star system | Chris Roberts, in two interviews of 2015, before release [R]; the rest of its networking was not found from its makers | Passengers told in the ship's frame; 64 bits from a body's middle: both ours already |
| **Kerbal Space Program**, the Luna mod | A server apart, its own program; others' ships shown between known states; **the server's time taken as a network clock does it**. A player who speeds time up gets a time of his own, an offset the server keeps; others' ships on a steady orbit are carried to his time, those in the air or falling stay where they were | The mod's makers, their page and wiki [R] | The server's time for all. Time sped up is for who works on the game: off while together |
| **Valheim** | A program anyone can run as the server; through Steam its ports must be opened, through its other backend all goes by a relay and no port is opened | Iron Gate's guide, 2024 [R] | Layout F, and why a relay spares the router |
| | The first player into an area works out what happens there; the server passes it on | Makers of mods and a hosting firm [S]. Not the makers | Close to ours: each machine decides what is its own |
| **Elite Dangerous** | Players' machines talk to one another, in groups of up to 32, met through the maker's servers; players report strict routers failing | Players on the maker's forum [S]; the one post that may be the makers' refused to be read | Layout D at scale, with the router trouble we would have |
| **Sea of Thieves** | Crews of four at the most; a shared world kept thin on purpose, another ship met every 15 to 30 minutes by its designer's estimate; five or six ships a server over the years | Wikipedia, in part [R], and the press [S]. Nothing by Rare on how it is built was reached | A world shared by few: a server's worth of players is small even there |
| **Deep Rock Galactic** | Four together. Who hosts: not said on the page read; one of the players, as far as is known | Wikipedia, in part [R]; [M] | Layout C; a reviewer met trouble connecting in one mission in five |

**What they share, and we take**: few together (4 to 32); a made world worked out alike on each machine, never sent; a ship as its own frame for who is aboard; one clock taken from the server.

## Home routers

- A router lets an answer in only where a packet first went out. Two players must each send to the other at the same moment, each told the other's outward address by a server both can reach. Where a
  router gives a new outward port for every destination, on either side, that fails; with such a router on both sides, a try gave 0.01 %. The author's own estimate for the plain method: it works
  over nine times in ten; and a relay is needed for the rest, and for networks that let no such traffic out [R: Tailscale, 2020, the first three fifths].
- Most programs that use WebRTC need a relay, by its own guide [R: webrtc.org]. A rented one: $0.05 a gigabyte at Cloudflare; from $99 a month for 150 GB at Metered [R].

## Prices read, 2026-12-24

| | What | Price |
|---|---|---|
| Steam | Its relay: traffic over Valve's own lines, the players' addresses never shown | No price on the page; for games on Steam (a place there: $100, given back after $1,000 of sales). No browser named |
| Epic | Its players' relay | The page came back empty: not read |
| Photon | Rooms on their servers | Free to 20 at once for development; $8 a month to 200 with 600 GB; $95 to 500 |
| Cloudflare | Rooms as small programs on their servers, by WebSocket | Free to 100,000 requests a day; from $5 a month; twenty incoming messages count as one request |
| Edgegap | A program of ours on their machines | $0.00115 a processor a minute; $0.10 a gigabyte |
| Fly.io | A small machine of ours | $2.19 a month (256 MB), $6.70 (1 GB); $0.02 a gigabyte out, in Europe and North America |
| Hathora | | Its address now leads to another firm's: not read further |

## Sources

Read 2026-12-24: gabrielgambetta.com, the four parts of "Fast-Paced Multiplayer"; gafferongames.com: "Snapshot Interpolation", "Snapshot Compression", "State Synchronization", "Deterministic Lockstep",
"What Every Programmer Needs To Know About Game Networking", "UDP vs. TCP", "Networked Physics in Virtual Reality"; developer.mozilla.org: WebTransport API and its constructor, RTCDataChannel,
createDataChannel, WebSockets API, WebRTC protocols, `connect-src` (in part); socket.io's "Emitting events" and "How it works"; webrtc.org, "TURN server"; tailscale.com, "How NAT traversal works" (in
part); the pages on github.com of tungstenite-rs, tokio-tungstenite, rustls, quinn, wtransport, web-transport, webrtc, str0m, matchbox, renet, naia, lightyear, ggrs, rust-socketio, pion/turn and
LunaMultiplayer with its wiki's "Timewarp"; nomanssky.com, the NEXT and Beyond updates; valheim.com, "A guide to dedicated servers"; gamersnexus.net, two interviews of Chris Roberts (2015);
partner.steamgames.com: Steam Datagram Relay (in part), Steam Networking, the app fee; the price pages of Photon, Cloudflare (TURN, Durable Objects), Edgegap, Fly.io, Metered; Wikipedia, "Sea of
Thieves" and "Deep Rock Galactic" (each in part).

**Refused, empty or not found**: Valve's "Source Multiplayer Networking" (refused); the Frontier forum's post on Elite's architecture (refused); Epic's page on its relay (empty); Hathora's prices (led
elsewhere); a page for `renet2` (none at the address tried). **Not looked for**: talks that exist only as video (Rocket League's, Overwatch's, Halo's), which would say more on vehicles and on guessing
ahead. No version number or date of any library was shown by the pages read: to be looked up the day one is asked for.
