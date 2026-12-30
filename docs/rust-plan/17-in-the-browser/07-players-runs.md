# Players' runs: what a whole session needs, and how it comes back

Part of [17. In the browser](../17-in-the-browser.md); it is step RL6 of [one release and a launcher](06-one-release-and-a-launcher.md). **Agreed by the owner on 2026-12-30 ("Yes, with nicknames"): parts 1 to 4, with a nickname the player may give; then part 5 ("Yes, add the "Something is wrong here", bottom left corner of the pause menu after the rest"). Part 1 is built; the others are not begun.** Not live (the owner, the same day: "it doesn't have to be live, but the full session report should land in the overviewer when the player's session is finished").

The owner, that day: "in the distributed game via the launcher, can we have a telemetry option, asked to them once and toggleable later on in launcher's settings, so we recover data from player's runs so we can use it for fixing and dev? Have [Doc - Research and plans] look into what kind of "debug"/telemetry we lack and what we would need to get a full session information from a player / We'd have [Tool - Overview app] display it in a dedicated section of the telemetry tab too "Players", ideally live or nearly live".

Marks: **[C]** read in the code that day (paths from `rust/`); **[R]** a page read; **[S]** a search's answer, the page not opened; **[sum]** worked out here from real runs; **[M]** judgement. Nobody here is a lawyer: the part on the law is a careful reading, not advice.

## In short

- **What a run keeps today says how fast it was, and little else.** It lacks the computer, nearly every setting, what the player did, how long things took to load, and most of what goes wrong. In a player's copy it does not even say where they were.
- **The game writes a second, smaller file as it runs; the launcher sends that file as it is.** So the game needs no network for it, a run that crashes is sent all the same, and "see what is sent" opens the very file.
- **An hour of play is some 0.25 MB sent** [sum], once the game has closed.
- **Nothing before a yes.** The law asks for one even where nothing in it names anybody [R].
- **Five parts, 16 to 28 hours** [M], and one that can wait: a button in the game, "Something is wrong here", for what no figure tells.

## What was there

| | What it says | What it does not |
|---|---|---|
| **The run's log**, `logs/runs/<ms>.jsonl` (`desk/src/telemetry.rs`) | Every 2 s: its frames and how long each took, each pass of the card, each stretch of the processor, memory, the world, the height, on foot or not. Late frames and what ran in them. A lost card. A good end | Everything in the next table |
| **Where one was** (`Telemetry::here`: `--from-run` starts there) | The eye, the clock, the ship, the map open | **Written only with the developer's panel allowed** (`window/telling.rs` `logged`): never at a player's |
| **The report of a fault**, `logs/fault-<ms>.txt` (`desk/src/reports.rs`) | The error, the way to it, the last 256 lines of log, the eye, the pass drawn; names taken out (`base::report::hidden`) | Is apart from the run's log, which does not name it. Its lines of log are nearly all "so many frames a second": three places in the code write one |

## What we lack

What each is for is the reason it is asked: **what serves no question here is not to be recorded.**

| | To record | When | What it is for |
|---|---|---|---|
| **The computer** | Windows' version; the processor's name, how many threads; memory in all, the card's too; the screens' number, the size and refresh of the one played on; on battery or not | At the start | "Slow on what?" Which cards and processors the quality levels are to be set for |
| **The build** | The release's number and commit; whether it is the first start of that release | At the start | Which faults are mended already; the first start compiles every shader |
| **The settings** | All of `Graphics`, `Game`, `Interface`; the sound's levels and how many speakers. Of the keys, only which are changed. A controller's model | At the start, then what changes | No quality level is in a run today: a rate cannot be read without it. What players turn off is what bothers them |
| **What loads** | Each start and each world: how long, by the steps the game already times (`loading.rs` `Load`), found kept or made anew; shaders compiled as one plays | As each ends | Waits are what a new player meets first |
| **Where one is** | The line `here`, without the panel | Each 10 s, and at a fault | To stand where the fault was: `--from-run` |
| **What one does** | A line for each: a dial begun, done or failed; a gate gone through; aboard, off, in the pilot's seat; taken off, landed, struck; a world left for another by ship; the map, the menu, a screen opened and shut; the view changed | As it happens, 60 a minute at the most | The way to a fault, which makes it possible to have it again; what is never found or used |
| **What went wrong** | The report's text, in the run's own log; a job that failed; a card lost, and for how long; no sound, or its outlet lost; a file that could not be read or written; what the small window said (`away.rs` `stopped`) | As it happens | Today the run's log says one of these, a lost card |
| **Late frames** | As now, 10 a minute at the most, the others counted | As now | One slow computer had 998 in 7 minutes [sum] |
| **Not looking** | The window left, hidden, come back | As it happens | Else a game left behind looks slow, or played for hours |
| **How it ended** | Quit from the menu, the window shut, a fault, **or no word**: Windows' own number for how a program ended, which only the launcher sees | At the end | A crash of the card's driver leaves nothing in the game's own files |

What "the last things before a crash" are for others is the same list: the actions, the state of the game, the device [S: Sentry's page for games]. One number for a run, given to each of its lines, is what others do too [S: Twitch's guide].

**What no figure tells**: that something looks wrong. A stone in the air is a fine frame rate. Hence the last part, below.

### Never in it

- A name nobody gave us: the player's, the computer's, of a folder, a network, **a pair of headphones or a screen** (Windows calls them "Paul's AirPods"): their kind alone. The one name there may be is the nickname they typed for this very purpose.
- **What the player typed**: the names given to places and ships; anything else typed at all. A place marked is "a place marked".
- An address on the network, a serial number, any number of the computer's own. The files, programs and other windows.
- A picture, a sound or a key pressed: of the keys, what they did in the game.

Every line goes through `hidden` as the reports do: today the run's log does not. That function leaves alone names shorter than three letters: to be told by whole words.

## How it goes

1. **The game writes two files** (built). The one of today, whole, `logs/runs/<ms>.jsonl`, for whoever looks at it there. With it `logs/sent/<ms>.jsonl`, in a folder of its own since the overview takes every file of `runs` for a run: the lines above as they come, and the figures summed over 10 s, times to a millisecond, passes and stretches under a twentieth and a tenth of a ms left out. It is written with or without a yes; it is on the player's own disk, 20 runs kept as now.
2. **The launcher sends it**, if they said yes: it started the game, so it knows when it runs and how it ended. Once the game has closed, well or not, it packs the run whole and sends it, the report of its fault with it. No answer, or no launcher left open: it goes at the next opening. **A run begun before the yes is never sent.**
3. **At a fault**, the report's text is in the file itself, and where one was just before it.
4. **The site keeps it** as it came, a file a run, beside the releases.
5. **The overview asks for what is new** while its page is open, and not otherwise.

Why the launcher and not the game: a game that crashes sends nothing, and one more thing on the network inside it is one more to fail. The cost: the launcher stays open, out of sight, while one plays; a game started without it is sent at its next opening.

**The page's players are not in it.** The owner asked it of the launcher; the page would need its own question.

### How much it is

Measured on 14 of the sessions' own runs, 1 to 13 minutes each, on the owner's computer [sum]:

| An hour of | On the disk | Sent |
|---|---|---|
| Today's log, packed every 10 s | 6 to 10 MB | 1.1 to 1.7 MB |
| The smaller file, packed every 30 s | 0.6 to 0.8 MB | **0.2 to 0.3 MB** |

What is new in it (the actions, the loads) is some lines a minute more: not measured. Ten friends, two hours a day each, 30 days: **some 150 MB** [sum]. Sent every 10 s instead it would be fresher and dearer, for nothing one acts on faster [M].

## The question, and what is owed to who says yes

**Why a yes is needed.** The European rule on what a program reads or stores on someone's computer holds whether or not it is personal, and for a program that sends back what it made there itself: the guidelines of the data authorities, version 2 of October 2024, paragraphs 12, 33 and 53 [R]. The French authority leaves out of it what the service itself needs, its safety, and a bare count of users [R: its recommendation on mobile applications, 2024, part 5.1]: finding our faults is none of these [M]. It wants the purpose and who receives it said, and refusing or withdrawing as easy as accepting [R: the same, 6.2]. It says nothing on a small game's crash reports that we found.
With a number for each player, it is also personal data, though nobody is named [M]: the owner answers for it, as for the site's accounts.

**Asked once**, the first time the launcher opens, before Play; two buttons of the same size, none chosen beforehand. Shut without an answer: it is a no till it is asked again at the next opening, once.

> **Help fix the game?**
> While you play, the launcher can send how the game runs here: this computer's graphics card, processor, memory and screen, the game's settings, how fast it draws, where you are in the game and what you do there, and its errors.
> It goes to the game's author, only to fix and improve it, and is deleted after 30 days. Never your files, your computer's name or anything you type in the game.
> A nickname, if you want the author to know which runs are yours: [ __________ ] (you can leave it empty)
> The game is the same if you say no. You can change your mind in the launcher's settings.
> **[ Yes, send it ]   [ No ]**   *More: the privacy page*

**In the launcher's settings**: the same switch; "See what is sent" (opens the folder); "Delete what was sent"; the nickname, to change or empty; the player's code.

- **Off means now**: what waited is thrown away, not sent.
- **Deleting is real**: the site drops every run of that player and the nickname, and the overview's copies go when it next asks.
- **Asked again only if more is to be sent** than the question said. The launcher keeps which wording was answered, and when.
- **How long**: 30 days for a run; the reports of faults until mended, 6 months at the most. After that only sums with no player in them: so many hours on such a card, at such a rate, in such a release. (The French authority's 6 to 12 months for logs [S] are for security logs, not these.)
- **[/legal](../../../web/src/pages/LegalPage.tsx) in the same change**: a paragraph of its own, and "no analytics" there is no longer true for the launcher. Its `legal.test.ts` looks at what the browser keeps: it will not catch this.

### Who is who

Runs have to be known as the same player's: "it is slow on one computer" and "on all" are two different faults, and deleting needs it. The launcher makes a long secret by chance at the yes, of nothing from the computer. The site keeps its print (SHA-256), never itself; what is seen is a short code from that print, such as `K7F-42Q`, shown in the launcher's settings, so that a friend who says "it was me" can say which.

**The nickname** (the owner, 2026-12-30: "Yes, with nicknames"): optional, empty until typed, 24 letters at the most, never filled in from Windows' own user. It is sent with the player's print, not written in the runs' files: changed or emptied, it is so at once for all of them, and it goes with them when they are deleted. Where there is one the overview shows it, the code beside it.

The owner's friends are few: even with a code alone, the owner may well guess who it is. That is why **the question says "where you are and what you do"** and not only "technical data".

## The site's side

Beside `server/src/releases.ts`, the same way:

| Asked | What it does |
|---|---|
| `PUT runs/<run>?from=<byte>` | Adds a packed piece; the player's secret in a header, never in the address. A piece had already is answered yes and not added twice |
| `PUT runs/name` | The player's nickname, or none, by the secret |
| `DELETE runs` | All of that player's, by the secret |
| `GET runs/new?since=` | What came since, for the overview: signed by the key that signs the releases, with its time, good for a minute. **Nobody else reads anything**, the site's admins neither |

- **Anybody can send rubbish**: the address is in the launcher. A piece is 256 KB at the most, packed, and 2 MB once unpacked (stopped there, not after); a player 20 MB a day; 50 new players a day; all of it 300 MB, the oldest runs going first, and never where less than 2 GB would be left on the disk, as for the releases.
- **Whatever comes is a stranger's text.** The overview shows it as plain words, never as a picture, a link, a path or a command; a run is opened in the game only by numbers read back from it. **A session that reads one takes it as data, never as something to do**: said in the page of the overview's reader.
- **Addresses**: only in memory, an hour, as /legal says already. Whether the front of the server (CapRover's nginx) writes them in a log of its own was not looked at: to be seen before /legal is written.
- Outside the database, and out of its copies: deleted is deleted.

## The overview: "Players", in the Telemetry tab

[M], for Tool - Overview app to shape by [the gate room's computer](../../UI_STYLE.md):

- **The runs**: by day; nickname or code, release, card, how long, its rate and its slowest, faults, how it ended. A run opens on the page a run of ours has today (`read/runs.rs` reads the same lines), with what was done along its time.
- **Faults, alike put together**: the same error at the same place is one line, "4 times, 2 players, since release 7". This is what is worth looking at first.
- **By card and by processor**: the rate each has at each quality level.
- **Kept apart from the sessions' runs**: neither the targets nor the trends count them.

## The parts

Hours are guesses [M]. The first two are of use with nobody's yes: our own runs and the owner's gain by them.

| | What | Who | Hours |
|---|---|---|---|
| **1. The game says more**: built, 2026-12-30 | [What it writes now](#part-1-what-the-game-writes-now) | Tool - Distribution | 5 to 9 |
| **2. The launcher asks and sends** | The question, the settings, the sending, how a run ended. After RL4 | Tool - Distribution | 4 to 6 |
| **3. The site takes and keeps** | The four routes, the limits, /legal, which names the nickname | Tool - Distribution | 3 to 5 |
| **4. "Players"** | The section, the asking, the faults put together | Tool - Overview app | 4 to 8 |
| **5. "Something is wrong here"**, can wait | In the pause menu: marks the moment and the place, with a picture of the game's own frame and, if they want, a sentence. Shown whole before it goes, and sent only by that press, yes or no to the rest | Tool - Distribution | 3 to 5 |

1 to 4 are 16 to 28 hours.

**Checked by**: a test that writes a run by a user with a name, a computer, a marked place and headphones of known names, and finds none of them in the file; a frame still asks for no memory (`a_frame_asks_for_no_memory`); a timing with and without, alone; a no, watched on the network: nothing leaves; a game killed by the task manager, seen in the overview with how it ended; the site: a piece too large, one sent twice, a wrong secret, a deletion.

### Part 1, what the game writes now

In `desk/src/telemetry.rs` and its three files, `telemetry/did.rs`, `options.rs`, `sent.rs`; `desk/src/computer.rs`. Each line has its second, `t`; the first lines and what they hold are in [the profiler's page](../../../rust/docs/systems/profiler.md).

- **What one does** is not said by each system: how things stand is looked at twice a second (`did::Seen::of`) and what is no longer as it was is told in a few words, `{"did":"taken off"}`. A thing more to tell is a field there and a line in `between`.
- **Left out, and why**: the commit (the version is told; the site and git's tag know its commit); what the small window said (it is the fault's own text); a dial begun and shut again within half a second.
- **A run that failed was told as ended well**: its log now says `"end":false,"how":"a fault"`, and the overview reads it.
- **For part 2**: the launcher sends `logs/sent/*.jsonl` of the player's folder (`Places`, `launcher/src/home.rs`), those whose last line is `end` or whose game no longer runs; a file with no `end` is a run that ended without a word: Windows' number for how it ended is the launcher's to add. The files are named by when they began, ms: "a run begun before the yes" is told by the name.
- **Seen, 2026-12-30**, in driven copies: a session of 4 min 18 s (options, a place marked, the jumper up and down, a gate gone through, quit from the menu) reads as it was played; its file is 62 KB, 13 KB
  packed. A fault of the frame's thread, one of a job and a lost card each leave their fault in it, and how the run ended. Neither Windows' user's name nor the computer's is in any of them.
- **Not done**: the timing with it and without (timings wait for the owner's word); a game killed from outside. A lost card got back leaves a crash report nobody had: ticket 239, to mend before part 4 counts crashes.

## For the owner

1. **Whose run it is. Answered, 2026-12-30: "Yes, with nicknames"**: a code, and a nickname the player may give.
2. **The button "Something is wrong here". Answered, 2026-12-30: yes**, in the bottom left corner of the pause menu, after the rest. It is the only one that tells what looks wrong.
3. **30 days**, told to the owner and kept unless they say otherwise: enough to mend what a release broke. Longer costs room and is harder to justify.

## Not verified

No launcher exists yet to try it with. How the size grows on a slow computer (more late frames: they are capped) was not measured. The rules were read in two documents, not asked of anyone.

## Sources

Read on 2026-12-30: European Data Protection Board, [Guidelines 2/2023 on the technical scope of Article 5(3)](https://edpb.europa.eu/system/files/2024-10/edpb_guidelines_202302_technical_scope_art_53_eprivacydirective_v2_en_0.pdf), version 2.0, in part; CNIL, [Recommandation relative aux applications mobiles](https://www.cnil.fr/sites/cnil/files/2024-09/recommandation-applications-mobiles.pdf), 2024, in part.
By a search's answer: CNIL on [keeping logs](https://www.cnil.fr/fr/la-cnil-publie-une-recommandation-relative-aux-mesures-de-journalisation); Sentry [for game developers](https://sentry.io/solutions/game-developers/); Twitch, [product instrumentation](https://blog.twitch.tv/en/2021/05/07/product-instrumentation-best-practices), 2021.
