# The launcher

## Job

What a friend downloads, one file: it installs itself for them alone, brings the game up to date from the site, starts it (the owner, 2026-12-29: "Ideally we'd have a proper Stargate Galaxy launcher that'd fetch the VPS for updated builds, so I can distribute it to my friends").
**Not its job**: what a release is, and how one goes out ([RELEASES](../../../docs/RELEASES.md)); what the game does away from the repository ([the window and the devices](window-and-devices.md)); the launcher of our own builds, `tools/launcher.ps1`.

## Owns

- `launcher/src/*`
- `launcher/build.rs`
- `launcher/tests/*`
- `painted/src/*`
- `tools/launcher.mjs`

**Door**: `Stargate Galaxy Launcher.exe`, the window; `--remove`; `--update`, its own word to the one that takes over in the middle of an update; for who tries it, `--home=<folder>`, `--site=<address>`, `--shot=<file.ppm> --as=<state>` (`picking`, the menu of Live and Dev open; `asking`, the question of the player's runs; `erasing`, that of the save; `seed`, one written); `--send`, its own word to one opened to send them, `--icon=<file.ico>`. `tools/launcher.mjs --site=<address>`, from `rust/`: builds it as a player has it. The crate `painted`: `paint` (`Painter`, `Sheet`, `Kept`, `Fade`), `gate::draw`, `icon` (`rgba`, `file`).

Door sum: `fbd843d5`

## In and out

In: of the site, `/galaxy/now.json` and `/galaxy/files/<sum>`, of Dev the same under `/galaxy/dev`; of the game, `logs/sent/*.jsonl` in the player's own folder; built into it, the site's address (`STARGATE_SITE`) and the key's public half (`releases.pub`).
Out, all of it in the folder the player chose, `%LOCALAPPDATA%/Stargate Galaxy` unless they did: itself; `Live` and `Dev`, a game each: `game/<number>`, a release whole; `release.json`, what the site told last, as it was signed; `coming`, what is on its way; `cache`, what the game keeps to load faster; and `places.json`, which of the two is played, how new this launcher is, where the player's own files are, which the game reads (`desk/src/away.rs`), a `Live` and a `Dev` there too: `%LOCALAPPDATA%/Stargate Galaxy/player` unless they chose another. `runs.json` and `sent.json`, what the player answered of their runs and what went; to the site, those runs, if they said yes (`/galaxy/runs`). And what Windows is told, for this user alone: a shortcut in the Start menu, one on the desktop if it is wanted, a line among the apps installed.

## How it is built

- **Nothing is taken that the key did not sign** (`list.rs`, `sums.rs`): the list and the order that makes it the current one, each signed, of the same number, and no order older than the last one taken: an old release sent again by somebody else is refused, a newer order of the owner's may go back. Every name in it stays in its folder. A file is looked at as packed, then as unpacked, and never written longer than its list says.
- **Live and Dev are two games in one place** (`list.rs` `Branch`, `home.rs` `Game`; the owner, 2026-12-30: "Below the install button should [be] a dropdown [to] choose which branch", "they just get two separate instances at the same place"): under Install, and under Play after. Each has its releases, its folder and the player's own files for it; the launcher, its shortcut and the two places chosen are one. The menu lists those the site has and those that are here (`work.rs` `offered`). What both have the same is downloaded once. The branch is signed: a release of Dev is never taken for Live's.
- **A release is another folder** (`brings.rs`): put together as `<number>.part`, what the one before has the same taken from it (the same file on the disk, a second name of it), the rest downloaded four at a time. It gets its name, then `release.json` names it, then the one before goes. Cut at any point, the one before is whole and is played; what had come goes on from where it was.
- **An update is told, and waits for the player** (`work.rs` `looks`, `offers`; the owner, 2027-01-01: "when there's an update, let the launcher tell the player, but let the player choose if he wants to update or not, he'll need to click an "update" button alongside the play one"): "Update" under the menu of the two games, small and lit (the owner, 2027-01-01: "Put the update button under the Live dropdown menu, and make it a bit smaller and "highlighted""), its number along the foot. Till it is pressed nothing of it is brought, the new launcher neither, and the version here is played; what that one lacks comes back of the same version, while the site has it (the last two). What is out is asked for as the launcher opens, after each game, and every hour it stays open (`glances`). The very first version, or that of the other branch picked for the first time, comes by itself: there is nothing to play without it. A launcher of before this one (0.2.1 and older) still takes the new launcher by itself, once; that one then asks.
- **The changelog is at the side** (`page.rs` `news`, `list.rs` `Version`; the owner, 2027-01-01: "the right part should show proper changelogs now"): every version, the newest first, its day, what is new in it, what is smoother, what is mended; while another is out, which are new to the player and which is installed. It comes in the signed list ([how it is made](../../../docs/RELEASES.md)); a release of before it (0.2.1 and older) tells of itself alone, as it did.
- **It renews itself first**, once "Update" is pressed (`work.rs` `renews`; the one that takes over goes on with the update, `--update`): Windows lets a program that runs be renamed, so the new one takes its place and is opened, this one ends. The new one can't be opened: the old one is put back. One opened so asks for no other of the same sum: two could else open each other without end. The two branches each bring a launcher: the one made last is kept (`places.json` `launcher`), or they would take each other's place at every turn.
- **It installs itself**: opened from anywhere but its own folder, its one button is "Install". Downloaded again though it is there, it opens the one there.
- **The two folders are the player's to choose** (`folders.rs`; the owner, 2026-12-30: "The user should be able to choose where to install the game, and where its "saved files"/"Documents" are stored too"), as it installs and in its settings after, each in Windows' own window for it. What is picked gets a folder of our name in it, unless it has that name or holds the player's own files already; a place with something else in it, or where nothing can be written, is refused with a word. What moves is copied, each file looked at, before anything of the old place goes; only what is ours goes, and a move that fails leaves all as it was. The game's folder moves with the launcher in it: the new one is opened, and lets go of the old one. Files of another time are where the player's own are to go: they are used, neither is written over.
- **The player's runs** (`runs.rs`; the owner, 2026-12-30: "a telemetry option, asked to them once and toggleable later on in launcher's settings"): nothing goes without a yes, nor a run begun before it; each goes once its game is over, whole, by this program opened with `--send` and no window, so that nobody waits for it. What goes is the very file the game wrote. How the site is to take it: [the plan's page](../../../docs/rust-plan/17-in-the-browser/07-players-runs.md).
- **The player's save** (`home.rs` `erases`, `page.rs` `save`; the owner, 2026-12-30: "they should be able to erase to generate a new one on next start"): the folder `save` of the branch shown, which the game makes ([a player's game](window-and-devices.md)). Asked twice, "Keep" under the first press; renamed, then deleted, so that half a save is never played. The line is there only while there is a save.
- **A seed can be forced** (`page.rs` `starts`, `work.rs` `visit`; the owner, 2026-12-30: "a little option to force a seed on the launcher? So it starts the game there at its gate (not loading the save at all so that when the option isn't used you have your normal save?)"): in the settings, "Start from", its "Save" / "Custom Seed" side by side (the owner, the same day: "more discreet, not in plain view", "a toggle to choose from "Save" / "Custom Seed""), the save again at each opening of the launcher; the line along the foot says when Play is not the save's. Play then tells the game `--world=<seed> --visit`: at its gate as in a new game, nothing of the save read, nothing written. A visit that stops by a fault does not count as one of the save's (`desk/src/reports.rs` `ended_well`): the next start is where the player was.
- **While one plays** its window is hidden; the game over, it comes back in front (the owner, 2026-12-31: "When exiting the game, make sure the focus gets back on the launcher again") and looks for what came out meanwhile, itself included: `a_game_that_ends_gives_the_launcher_back`. By a fault, it says so in place of looking.
- **Drawn by the processor** (`painted`, the overview's own painter): the graphics card is the game's. It moves nothing while nothing changes.
- **For any 64-bit processor**, where the game asks for AVX2 and stops without a word: it is what says so, before anything is downloaded.

- **A game that is open is known** (`home.rs` `playing`; tickets 243, 246), whoever opened it, by the file it has to itself in its player's folder (`open.txt`, desk's `away::alone`; a second copy of the game says so and does not begin): while it is, it is not opened again, no save is erased, nothing moved nor removed.
- **It closes at once**: what is asked of the site is given 3 s to end, a move all it needs.

## What is modular

Something more to set: a row in `page.rs` `settings`; something it does: `work.rs` `Do`. A state: `At`, its words in `page.rs` `within` and `foot`, its picture in `main.rs` `shot`.

## What must hold

- What node signs is known by Windows, and another text, key or signature is not: `what_node_signs_is_known_here_and_nothing_else`.
- The next release brings only what changed; what is no more in it goes: `a_release_comes_whole_and_the_next_brings_only_what_changed`.
- A cut leaves the game that was, and what came is not asked for again: `a_cut_leaves_what_came_and_the_game_that_was`.
- Changed on the way, too long, too short, not what its list says: refused: `what_was_changed_on_the_way_is_refused`.
- Another's key, another's order, an old order given again: refused: `only_what_the_key_signed_is_taken_and_never_an_older_order`.
- A site that can give no file from its middle gives it whole again: `a_cut_leaves_what_came_and_the_game_that_was`.
- A file an antivirus holds for a moment is waited for, not given up on: `a_file_held_a_moment_by_another_is_waited_for`.
- No name leaves its folder: `no_name_leaves_its_folder`.
- No room on the disk is said before anything is asked for: `it_says_so_where_there_is_no_room`.
- With no network the game here is played; a missing or damaged file comes back; removed, the player's own folder stays: `with_no_network_the_game_here_is_played_and_a_missing_file_comes_back`.
- A folder that holds something else is refused, and nothing is made before it is asked: `what_would_mix_with_something_else_is_refused`, `what_is_picked_gets_a_folder_of_our_name_and_nothing_is_left_of_the_look`.
- The player's files move whole, others' stay, a move that fails changes nothing: `the_players_files_move_whole_and_the_game_knows_where`, `a_move_that_fails_leaves_all_as_it_was`; the game's folder too: `the_game_moves_with_its_launcher_and_the_players_files_stay`.
- The game never goes where saves are, nor inside what it lets go of: `a_game_never_goes_where_saves_are_nor_inside_itself`; a copy of the player's files cut short is not taken for them: `a_copy_cut_short_is_not_taken_for_their_files`; a game that is open is known: `a_game_that_is_open_is_known`.
- The game keeps the player's files where the launcher says: `the_players_files_are_where_the_launcher_says` (desk).
- Live and Dev each have their own, neither touches the other's, an older launcher of the other branch is left alone: `live_and_dev_are_two_games_in_one_place`.
- Opened twice, the one there comes to the front at once; one opened by another that closes waits for it: `a_second_launcher_gives_way_at_once_and_one_that_closes_is_waited_for`.
- Removed from another disk than the temporary folder's, a copy of it there does it, once it has closed; what is still held is waited for, half a minute, then named: `what_is_still_held_is_waited_for_then_named`.
- No run goes without a yes, nor one begun before it: `nothing_goes_without_a_yes_nor_what_was_before_it`; a run still played waits: `a_run_still_played_waits_and_one_the_site_refuses_is_not_asked_again`; cut, it goes on from there, nothing twice: `a_long_run_goes_in_pieces_and_goes_on_from_where_it_was_cut`; what is deleted is, and is said so only then: `the_nickname_goes_when_it_is_changed_and_all_is_deleted_when_it_is_asked`; over a real connection, never whose it is in the address: `what_is_sent_arrives_as_it_was`.
- A save is erased whole, nothing else of the player's with it: `a_save_is_erased_whole_and_nothing_else_of_the_players`.
- A seed written is played, figures alone, the save is where the toggle says so, and with none written nothing is played: `a_seed_is_written_and_played`; the game keeps nothing of a visit, and one that stops leaves the save's place: `started_by_a_double_click_it_goes_on_where_the_player_was`, `a_visit_that_stops_says_nothing_of_the_save` (desk).
- An update is told and waits, the version here is mended as it is, and a cut leaves both there to choose: `an_update_is_told_and_waits_for_the_player`.
- A new launcher that can't be opened leaves the old one: `a_new_launcher_that_cant_be_opened_leaves_the_old_one`.

## Why so

- **Windows' own network and sums** (WinHTTP, CNG): its certificates and proxies, nothing of ours in what everything rests on, and no library more.
- **A folder a release, not one put right in place**: a file replaced while another is not yet would be a game of no release at all.
- **The one before is not kept** once the new one is whole: the owner goes back for everybody by an order; and it is 70 MB.
- **The player's files are not in Documents of themselves**: OneDrive often sends all of Documents away as it changes, and the game writes there every few seconds. Who wants them there picks it.
- **Not signed for Windows**: its blue window ("More info", "Run anyway") meets a friend once, at the first start. Only a paid certificate lessens it (the owner has the choice: the plan's page).

## Cost

Closed while nobody plays. Open and hidden while one does, it waits for the game's end and draws nothing.

## State

Works, tried whole on 2026-12-30 from a site on this computer: installed, renewed, moved to another folder, Live and Dev, no network, a game stopped, a file changed at the site, removed. Not yet given to anyone, nor opened on a computer without our tools ([the plan](../../../docs/rust-plan/17-in-the-browser/06-one-release-and-a-launcher.md), RL5).
