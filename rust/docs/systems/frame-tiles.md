# The frame tiles

## Job

A program of its own, for the kit of tools to come (the owner, 2026-12-21: "a standalone program that'll end up in our Creation Kit equivalent"): a video on this computer as tiles of its frames, to find a shot of the show quickly (the gate, the DHD, the jumper, a set, a planet). Every frame, every N frames, every N seconds, or the first frame of each shot; the tiles made as they come into view; one seen large and stepped a frame, a second, a tile at a time; the frames chosen saved as PNG, or their times copied, or tagged in the show's resources (with pictures of elsewhere, pasted or put in by hand) for the sessions to come to work from.
**Not its job**: playing a video, its sound; anything of the game's.

## Owns

- `frames/src/main.rs`
- `frames/src/chrome.rs`
- `frames/src/lib.rs`
- `frames/src/app.rs`
- `frames/src/side.rs`
- `frames/src/grid.rs`
- `frames/src/viewer.rs`
- `frames/src/spacing.rs`
- `frames/src/probe.rs`
- `frames/src/decode.rs`
- `frames/src/scan.rs`
- `frames/src/outside.rs`
- `frames/src/resources.rs`
- `frames/src/gallery.rs`
- `frames/src/settings.rs`
- `frames/src/page.rs`
- `frames/src/names.rs`
- `frames/src/transfer.rs`
- `frames/src/select.rs`
- `frames/tests/frames.rs`
- `frames/tests/moved.rs`
- `frames/tests/select.rs`
- `ui/src/input.rs`

**Door**: `frames [video] [--ffmpeg=<folder>]`, from `rust/`: `cargo run --release -p frames -- "<video>"`. `--resources=<folder>`: the show's resources kept there, for this run. In the crate, the tool for any window of egui's (its runner's, the Ascended Editor's Tools tab to come, [its contract](../../../docs/ascended-editor-plan/03-tabs.md) §5, on its branch till merged): `frames::FrameTiles` (`new(ctx, tools, video)`, `kept_in` (its settings in a file given, or none), `open`, `set_resources` (the runner's), `set_budget(pixels)`, `ui(&mut self, &mut egui::Ui, keyed: bool)`, `settings`, `held`, `chosen`), `frames::HELP` (its `ui::help::Page`, [the screens](screens.md)'; `ui::input` is the Ascended Editor's, made on its branch, here as it is there till that is merged, then its page's alone), `frames::VIEW_KEYS` and `TILE_KEYS` (its keys, the large view's and the tiles'), `frames::is_video` and `VIDEOS`, `frames::BUDGET`, `TILE`, `WIDE`, `TALL`, `shares`, `Choice`, `frames::Msg` and `frames::Sent` (what its threads send it), `frames::settings` (`Settings`, `file`, `read`, `write`, `changes`, `writer`, `start`, `Started`), `frames::spacing` (`Rate`, `Spacing`, `Tiles`, `Score`, `cuts_of`, `runs`, `run_of`, `time_written`, `times_text`), `frames::names` (`frame_name`, `video_short`, `show_of`, `episode_of`, `slug`, `free`, `MOST`), `frames::transfer` (`transfer`, `start`, `Moved`, `same_folder`), `frames::select` (`Clicks`: `click`, `opened`, `at`, `reset`; `Held`: `of`, `at_click`), `frames::resources` (`Shelf`, `Read`, `Tag`, `Files` (`hold`), `write_array`, `first_folder`, `first_of`, `beside_checkout`, `load`, `read_shelf`, `read`, `list`, `add`, `added`, `shown`, `tags_of`, `add_tag`, `tag`, `untag`, `tag_all`, `untag_all`, `frame_line`, `kept_line`, `pictures_in`, `day_written`, `moment_written`, `tag_frames`, `retag`, `paste`, `show`, `HOME`, `NAME`, `TAGS`, `INDEX`, `PICTURES`, `KINDS`, `README`), `frames::gallery` (`Gallery`, `THUMB`, `held`, `thumb_arguments`), `frames::probe` (`Tools`, `Video`, `probe`, `read`, `fraction`), `frames::decode` (`Decoder`, `Run`, `Picture`, `arguments`), `frames::scan` (`Scan`, `read_line`), `frames::outside` (`save`, `png_arguments`, `first_folder`, `pick_video`, `pick_folder`, `pick_resources`, `copy`).

Door sum: `9c21a018`

## In and out

In: a video's path (the command line, the Open button, a file dropped on the window); ffmpeg's and ffprobe's answers; the mouse and the keys; the clipboard's picture when pasted; the show's resources (their tags, their index, every picture in them). Out: the window; PNG files in the folder picked (at first `<video> frames` beside the video), named short; times on the clipboard; frames and pictures kept in the show's resources, their tags, their index and its page; its settings, in `%APPDATA%\Stargate\frame-tiles.json`. Nothing leaves the computer; nothing else is kept once the window shuts.

## How it is built

**ffmpeg reads the video**, any codec it knows: H.264, HEVC (8 or 10 bit), MPEG-2, AVI's. (Tried first as a web page: Edge plays H.264 in Matroska, AC3 sound and all, but neither HEVC nor MPEG-2 nor AVI, so a page would have needed a copy made first.) `probe.rs` asks ffprobe for the picture's size as shown (a DVD's pixels are not square: its sample aspect ratio), its rate as a fraction (24000/1001), its length, and how long after the file's start its picture begins (ffmpeg's seeks count from the file's start).

**A frame is its number**: frame n starts at n / rate. To have it, ffmpeg is told to seek half a frame before it (`Rate::seek_to`): its exact seek drops every frame before that time, so the first that comes is n, whatever the key frames, and a millisecond's rounding in Matroska's times can't land on its neighbour. The test decodes a clip made by ffmpeg whose every frame's colour says its number, key frames 50 apart with B frames, and finds each frame asked.

**The decoder** (`decode.rs`): four of ffmpeg's processes at once, on threads of their own (each waits on its process the whole time: not the jobs' pool's work). The tiles wanted are cut into runs (`spacing::runs`): frames at most 96 apart, 24 at most, come from one process that seeks to the first and reads on (`select='eq(n,0)+eq(n,48)+…'`), cheaper than a seek back to a key frame for each; each picture is brought to the tile's size by ffmpeg (`scale`) and sent as RGBA as it comes. What is asked replaces what was asked and not begun; a process stops at its next frame once nothing it has left is wanted, so a fast scroll leaves nothing behind. In view first, then the three rows after, then the one before.

**The tiles** (`grid.rs`): egui's scroll area, only the rows in view laid out; each picture an egui texture (drawn by `draw::screens`, as the game's menus are), kept up to their share of the tool's budget, the least lately seen let go first, asked again if the tiles grow; no more asked than the share holds, those in view first (else those decoded would let go of those in view). The large view (`viewer.rs`) decodes the frames round the one shown at its own size (6 behind and 18 ahead at most, as its share holds), so a step shows at once; till a frame comes, the nearest is shown dimmed.

**Its budget on the card** (`set_budget`, `shares`): all its pictures held under a number of pixels, half the tiles', a quarter the large view's, a quarter the resources' pictures'; 128 million by default (some 512 MB: 64 million the tiles', as before, and some 385 of the resources' pictures); the editor gives some 16 million beside a world. Set lower, they are let go at once; dropped, all go.

**The shots** (`scan.rs`): ffmpeg's scene score of every frame (`select='gte(scene,0)',metadata=print`, on pictures 160 wide, for speed), read as it goes with its progress; every frame's score kept, so the threshold moves the cuts at once with no new scan (`spacing::cuts_of`: over the threshold, and 0.4 s after the last cut, so a flash is one). Each cut's tile is the first frame of its shot, exactly. A 3-minute clip at 1080p is scanned in some 10 s.

**Outside** (`outside.rs`): a frame saved is made by ffmpeg from the video itself, at its full size as shown, named as those kept (`names.rs`); the dialogs to open a video or pick a folder are Windows' own, by PowerShell, as the clipboard is; each in a thread of its own, its answer a `Msg`.

**The show's resources** (`resources.rs`, `gallery.rs`; the owner, 2026-12-22: "select multiple frames and flag them [...] in a documented "show-resources" folder that you can go through later on for references", "Let me paste screens manually inside [...] too", "Labels should be more like TAGS, that I can assign a picture or frame selection to, tags can be manually created or created by you for me to research later"). Kept out of the repository, which is public: in the folder the owner chose with "Choose the folder" ("Or just make it possible to choose the folder manually"), remembered in `%APPDATA%\Stargate\frame-tiles.json`; else in the owner's database, `D:\Stargate\ShowRefs` ("keep a databse of these on D:/Stargate/ShowRefs"), where that drive is; else beside the main checkout of the repository the program was built in (the first folder up from the program whose `.git` is a folder, a worktree's being a file), `show-resources/`; else in the user's Documents; or, for one run, where `--resources` says. In it: `pictures/`, the frames (chosen by clicks, as below, or K; F in the large view) made by ffmpeg at the video's full size as saved, a frame kept again being the same picture, and the pictures pasted (the clipboard's picture, or picture files copied, by PowerShell); pictures the owner puts anywhere by hand; `tags.json`, the tags (the owner's, added in the tool, and those a session adds by hand, `"by": "claude"`, with what to find, shown amber until a picture has one); `index.json`, a picture a line, its tags, the note, where it came from (the video, its time and frame; the clipboard; a file; by hand); README.md, which says all this to the sessions, written again each time. Both JSON files are read again and written whole under one lock at each change, in a thread, their answer a message; one that can't be read is never written over (its fault shown). Tags given again in other letters' case are the ones already there. The **Resources** tab shows every picture as tiles with their tags (the folder listed in a thread; each picture read by ffmpeg at 384 x 216 in two threads, as many kept on the card as its share of the budget holds): all, those with every tag picked, or those with none; the chosen are given the tags picked or have them taken. **Choosing** (`select.rs`, the video's tiles and the resources' pictures alike; the owner, 2026-12-22: "selecting a frame can be done by clicking anywhere on its tile instead of just the checkbox, and double clicking should open the frame instead of single click", "Add a way to deselect frames", "The deselect should also work with CTRLand Shift multi select"), as Windows' Explorer: a click anywhere on a tile, Ctrl held or not, chooses it or lets it go, the others kept; Shift+click, the run from the tile last clicked without Shift, in place of those chosen; Ctrl+Shift+click, the run added; either lets the run go if it was all chosen; a double click opens it (its first click undone); "Deselect all", or Esc on the tiles. Their keys are hinted in the tiles' bottom right (`viewer::tile_hints`, from `page::TILE_KEYS`), in as many rows as the width asks. [docs/KNOWLEDGE.md](../../../docs/KNOWLEDGE.md) points to it, under the show.

**The frames' names** (`names.rs`; the owner, 2026-12-22: "rename each frames with relevant informations for Claude (and keep the names short, without spaces)"): `<show>-<episode>_<time>_<tags>.png`, 40 letters at most: the show by the video's name and its three nearest folders (`sg1`, `sga`, `sgu`, `sgi`, `sgo`), the episode by its name (`S01E02`, `s1e2`, `1x02`); with no episode, its name's first 16 letters; the time from the start to the millisecond (no two frames share it), the tags in their order, each whole, as many as fit. A name taken gets `-2`, `-3`.

**The folder changed** (`transfer.rs`; the owner, 2026-12-22: "When changing the storage folder, already tagged and kept images should transfer"): "Choose the folder" moves to it, in a thread, every picture the index has and every one of `pictures/`, the frames given their names on the way, their lines and the tags joined to those there (none twice, whatever their case); nothing there written over, a picture whose name is taken staying where it was with its line, and said; the pictures put in by hand with no tag stay (the owner's own). Refused whole if a list there can't be read. Then the new folder is read. The same folder chosen again: its frames renamed in place. Nothing is tagged meanwhile.

**One door** (`app.rs`, for the Ascended Editor's Tools tab, as its plan's part 03 §5 asks, items 3 to 7 and 9): `FrameTiles` keeps its own channel; each message a thread sends it asks egui for a frame (`Context::request_repaint`), and is taken in at that frame. Whatever window holds it only calls `ui`, and wakes as egui asks: the runner by `set_request_repaint_callback` (winit's user event), drawn only when something changed. `ui` draws only inside the rect it is given (clipped to it), with no frame nor title of its own; from 40 by 28 units (`WIDE`, `TALL`) the settings beside the tiles, under it all in one column that scrolls (the header, the tiles as tall as the rest, the settings, the figures in rows), the large view's bar and hints in rows as its width asks. Its keys are read only when told it has them (`keyed`; its runner: always). **No frame waits**: `new` returns at once, its settings and its resources' tags read in a thread (`settings::start`), the video given opened after (it needs ffmpeg's folder); every read and write of the resources' files, the folder listed, Explorer opened, each in a thread, its answer a message. **Dropped, it waits for nothing**: the decoder's and the pictures' threads end on their own (at their next frame, their next picture), the scan's ffmpeg is ended and waited for in a thread of its own. **Its help** (`page.rs`): `frames::HELP`, a `ui::help::Page` (what it is for, its parts, its keys), the "?" of each part its words, the large view's hints its keys (`look::hinted`, laid in rows by `look::hint_width`). The runner's keys reach egui by their names (`ui::input::key_of`, as the editor's).

**Its settings** (`settings.rs`), in `%APPDATA%\Stargate\frame-tiles.json`, shared by its runner and the editor (which keeps nothing of it): where ffmpeg is, the folder frames are saved in (kept for the next videos; "Beside the video" lets it go), the resources' folder chosen, the spacing, the tiles' size, the last video and the frame last seen of it. Read as it opens; with no video given, the last one opened again if it is still there, back at that frame. Each change written by a thread of its own, only the keys changed, the others' kept (another program's too); a file that can't be read is never written over.

**The window** (`chrome.rs`, the runner's alone): ours from edge to edge, as Stargate Galaxy Launcher (dev)'s (the owner, 2026-12-22): no border nor title bar of Windows'; the frame at its edge, its corners cut and see-through (DirectX 12's picture composed by Windows, `DxgiFromVisual`, premultiplied; on a card without, the corners are the ground's); moved by its heading, twice the whole screen; sized by its edges, 8 pixels, and its cut corners; put away, the whole screen and close drawn at the top right, lit where pointed at. Built for use, no console beside it.

The look is the gate room's computer (docs/UI_STYLE.md at the root of the repository), by `ui::look`: its frame, headings after a lime square, its buttons, the figures in tiles along the bottom, the keys in the bottom right corner of the large view.

## What is modular

- **A spacing**: a `Spacing` and its tiles in `Tiles::new` and `Tiles::frame_of`; its button in `side.rs` (`settings`) and `app::Choice`.
- **A figure in the strip**: a line of `side::strip`.
- **A key of the large view**: `viewer::keys`, and its line in `page::KEYS`, before the tiles' (its hint, and the editor's Helpbook); of the tiles: `select.rs`, and its line after them.
- **A setting kept**: a field of `settings::Settings`, its key in `json` and `of`, its value in `FrameTiles::settings` and `started`.
- **A show known in names**: a line of `names::show_of`.
- **What the index keeps of a picture**: `resources::frame_line`, `kept_line`; the folder's page, `resources::README`; the pictures taken, `resources::KINDS`.
- **How many processes, how near a run's frames**: `decode::WORKERS`, `NEAR`, `MOST`; the pictures kept: `app::BUDGET`, shared by `app::shares`.

## What must hold

- Frame n is found again from its time, its time to the millisecond and its seek: `a_frame_is_found_again_from_its_time_and_from_its_seek`.
- Each spacing gives its tiles in order: `each_spacing_gives_its_tiles_in_order`.
- A time is written to the millisecond: `a_time_is_written_to_the_millisecond`. A frame is named short with no space, by its show, episode, time and tags, 40 letters at most: `a_frame_is_named_short_with_no_space_by_its_show_episode_time_and_tags` (in `moved.rs`).
- The resources move with their folder, their frames renamed, their tags joined, nothing written over, the owner's own left: `the_resources_move_with_their_folder_their_frames_renamed_nothing_written_over`; the same folder chosen again renames its frames, and a folder whose lists can't be read is left: `the_same_folder_chosen_again_renames_its_frames_and_a_folder_whose_lists_cant_be_read_is_left` (in `moved.rs`).
- With ffmpeg there: a click anywhere on a tile chooses it, again lets it go, Ctrl+click one more, Shift+click a run in place of the others, again on it lets it go, Ctrl+Shift+click a run added, Esc lets all go, a double click opens it choosing nothing, the keys hinted: `a_click_anywhere_on_a_tile_chooses_it_again_lets_it_go_and_a_double_click_opens_it`; the rules alone (in `select.rs` of the tests): `a_click_ctrl_held_or_not_chooses_one_or_lets_it_go_the_others_kept`, `shift_chooses_the_run_from_the_last_tile_clicked_in_place_ctrl_shift_adds_it_either_lets_a_whole_run_go`, `a_double_click_undoes_its_first_click_and_a_run_starts_where_nothing_was_clicked_at_the_tile_itself`, `the_keys_held_are_read_as_ctrl_shift_or_both`.
- A cut is a score over the threshold, one in a flash: `a_cut_is_a_score_over_the_threshold_one_in_a_flash`.
- Frames near each other are read in one run: `frames_near_each_other_are_read_in_one_run`.
- A run seeks before its first frame and keeps its frames, at its size: `a_run_seeks_before_its_first_frame_and_keeps_its_frames_at_its_size`.
- ffprobe is read with the picture as it is shown: `ffprobe_is_read_with_the_picture_as_it_is_shown`.
- ffmpeg's scene lines are read: `ffmpegs_scene_lines_are_read`.
- With ffmpeg there (else said and passed): the frames decoded are those asked, `the_frames_decoded_are_those_asked`; the scan finds the cut, `the_scan_finds_the_cut`.
- Shift+click chooses the tiles between, either way, a thousand at most: `shift_click_chooses_the_tiles_between_either_way_a_thousand_at_most`.
- The resources go to the folder chosen, else the owner's database where its drive is, else beside the main checkout (from a worktree too), else the Documents: `the_resources_go_to_the_owners_database_where_its_drive_is`, `the_resources_lie_beside_the_main_checkout_from_a_worktree_too`.
- The settings are read in their ranges, and written keeping the others' keys, the changed only (never the resources' folder but when chosen); a key none taken out; a file that can't be read never written over: `the_settings_are_read_in_their_ranges_and_written_keeping_the_others_keys`. It opens at once, then reads its settings (a video no longer there not opened again) and keeps them as they change: `it_opens_at_once_then_reads_its_settings_and_keeps_them_as_they_change`.
- A video is known by its kind: `a_video_is_known_by_its_kind`. The help page says every part and every key, of the large view and of the tiles: `the_help_page_says_every_part_and_every_key_of_the_large_view_and_of_the_tiles`.
- A tag is added, and the tags read, in threads: `a_tag_is_added_and_the_tags_read_in_threads`.
- It draws only inside the rect it is given, at 1600 by 900 points and at 320 by 600, the large view too: `it_draws_only_inside_the_rect_it_is_given_however_small`.
- Its pictures are held under the budget it is given, at once and after: `its_pictures_are_held_under_the_budget_it_is_given`.
- Dropped, its decoder, its pictures' reader and its scan wait for nothing, a thread of theirs held two seconds: `dropped_its_decoder_its_pictures_reader_and_its_scan_wait_for_nothing`.
- Tags are kept once whatever their case, those a session asks for shown as asked, then those only pictures have, each with its count: `tags_are_kept_once_whatever_their_case_and_a_session_asks_for_some`.
- A picture is tagged once a tag, untagged keeping its line: `a_picture_is_tagged_once_a_tag_and_untagged_keeping_its_line`. A frame's line says what, where and when: `a_frame_line_says_what_where_and_when`.
- Files that can't be read are never written over: `files_that_cant_be_read_are_never_written_over`. Every picture of the resources is found, those put in by hand too, and shown all or by the tags picked: `every_picture_of_the_resources_is_found_those_put_in_by_hand_too`.
- With ffmpeg there: frames tagged are kept in `pictures/` and indexed once, the page written, `frames_tagged_are_kept_in_pictures_and_indexed_once`; a picture is read for its tile at one size, fitted, `a_picture_is_read_for_its_tile_at_one_size`.
- The runner's keys reach egui by their names: `the_runners_keys_reach_egui_by_their_names`.
- The window's edges size it and its middle does not; a cut corner sizes it by both its sides: `the_edges_size_the_window_and_its_middle_does_not`, `a_cut_corner_sizes_by_both_its_sides` (in `chrome.rs`).

## Why so

ffmpeg and ffprobe (LGPL or GPL, as built) are programs the owner has, started as such, never linked or shipped: given by the PATH, or `--ffmpeg=<folder>`. No library of its own: the window (winit), the card (wgpu), the layout (egui) and its drawing (`draw::screens`) are the game's. Windows' dialogs and clipboard by PowerShell: no library, and no `unsafe` outside the crates allowed it.

## Cost

A screen of 42 tiles of a 1080p H.264 video, every frame, after a jump: made in some 1.5 s; every 2 s, in under a second. Not timed on an episode of the show (none here: the repository is public).

## State

Works on Windows, tried on clips made by ffmpeg (H.264 and HEVC 10 bit in Matroska): tiles, the large view and its steps, choosing (Ctrl+click, Shift+click; since, a click anywhere and a double click), saving, the shots' scan; its window moved by its heading, sized by an edge, the whole screen and back, closed by its own; tags made, given to chosen frames and to the frame shown (F), a picture pasted from the clipboard, one put in by hand tagged and untagged in the Resources tab, a tag a session asked for shown amber, all on a folder of resources made for the test. Since (2026-12-22): tiles chosen by a click anywhere, one let go by a click again, all by Esc, one opened by a double click (nothing chosen by it), frames tagged under their short names (`sga-s01e02_00-02.002_gate-test.png`, the clip in a folder named for the show), the folder changed: its pictures and tags moved, its old frames renamed, a file of the same name there not written over and said. Not tried: copying times (the clipboard), the Open, Folder and Choose the folder dialogs (each a PowerShell line), picture files copied then pasted, an episode of the show. Not on other systems: the dialogs and the clipboard are Windows'.
