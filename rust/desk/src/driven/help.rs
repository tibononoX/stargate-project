//! What the orders are, a line each: told to who asks for `help`, and by `tools/drive.mjs`; how each is read is `orders.rs`.

pub const HELP: &str = "a line each, done in turn; a name in \"quotes\", its number after it if there are several, or its row's before it (\"Seed ›\"); # a remark
 One gone wrong: told, with a picture (wrong.png, wrong-2.png); what hung on it is left, and the list goes on at its next world, spot, go, be or respawn (or, in the
 editor, wormhole, ground, sound), or at its close. The answer is short; every order's own is in answer.txt (or drive.mjs --whole)
  stop at the first   from here on, one gone wrong ends the list (a list that is one long walk)
 by goal, in the game: each does all it takes and is done when its effect is there, or says why not
  sit \"the pilot's seat\"   the ramp lowered, the door opened if they are shut, gone aboard, sat down: from wherever one stands
  use \"the ramp\"    walked to if it is not in reach, looked at, F pressed, waited for; \"the door\", a seat, \"the DHD\" (its dome)
  walk \"the ramp\"   to where F acts on it, round what stands in the way; \"the DHD\", \"the gate\" (3 m before it)
  engine on, engine off   the jumper's, from its pilot's seat (its power is up by itself while anyone sits there)
  leave             up from the seat
  fly up 200        from a pilot's seat: its engine on, up (or down) till it hovers so high over the ground, m; hover 8: the same
  fly to \"the gate\" [500]   up, its nose turned to it, in flight mode, its throttle at its notch, brought in by the game's own approach: done once it hovers beside it (then so
                    high, if that is said); 25.9,41.3, or anything find knows: fly to \"a lake\"
  land              out of flight mode if it is in it, straight down till it stands on the ground; land at once: stood there, not flown (the console's)
  dial \"Chulak\"     the DHD walked to, each symbol of that world's address looked at and pressed, then its dome: done once its wormhole
                    is open and calm; a world by its name, its address or its number; open to elsewhere, the gate is shut first;
                    dial \"Chulak\" at once: the gate dials by itself, nobody at the DHD (the console's)
  through           into the open gate, on foot, and out of the one there: done once one stands before it, all of that world in
  wait \"the ramp\" down [10]   till it is so, by the names and the words here and the orders' answers use
 by hand
  key W             pressed and let go of; key W+Shift 3: held 3 s, together
  hold W, release W  held till let go of (release: all of them); hold W 6: 6 s, as key W 6
  type \"3000\"       typed
  turn 40 -5 [1]    the view turned right and up, degrees, over so many seconds, by the mouse, while it is caught;
                    turn 40: right alone. In a seat: the ship itself by its stick, in the air, its engine on; else one's head (at the controls, by free view)
  face \"DHD\" [1]    the view turned to look at it: \"gate\", \"DHD\", \"jumper\", its ramp, a seat, \"the sun\";
                    flying free, or at a ship's controls in space, any body of its system by its name or its end: \"4b\"
  mouse 300 -20 [1] the mouse moved so far right and down, as the device counts
  pad X+left:-1,0 1 a controller's button X down and its left stick pushed left (each right and down +, -1 to 1), 1 s, then let go; its buttons A, LB,
                    d-pad-up, right-stick-in...; pad hold X: till the next pad; pad alone: all let go
  point 812,300     the pointer put there, px of the window; point \"Grass\": on what is so named
  click [right|double] [812,300 | \"Grass\" 2]   pressed there, or where the pointer is
  drag [right] 100,200 300,400 [0.5]   its button held from one to the other (places or names), the mouse moved as much
  wheel -3          turned, lines
  pick \"Page\" \"Cacti\"   one of a dropdown's: opened, then clicked
  set \"Height\" 2.5  a bar moved till its figure is that one (a length in m); set \"Height\" 40%: so far along it
  wait 2            seconds, 60 at the most; wait settled [120]: till all is in round the eye, or so long: then on, and the
                    pictures say what is not in (wait settled or stop: it goes wrong); wait \"Saved\" [10]: till it is on the screen; wait no \"Saved\" [10]
  expect \"the ramp\" down   right or wrong, now: a state by its name (here's and screen's names), \"speed\" over 50 (or under, about) a figure of here all's or a bar's,
                    \"Saved\" on the screen, no \"Saved\". Wrong: it counts as gone wrong, with a picture, and all that follows is done all the same. wait takes them too
  keep \"aboard\"     this moment kept in this run: where one is, on foot, sat or flying, every ship, the gate, the hour; back \"aboard\": put back as it was, as often as one
                    likes (not the menus, nor the HUD's pages)
  do \"boarding\"     in a list or to drive.mjs: the orders of rust/looks/boarding.txt in its place, a short check of one main thing of the game
  here [all]        where one is, what stands round one, what F would do; all: the frames' figures, the clock and the like too
  held              what the graphics card's memory holds, by its names, the largest first, and how much of what was taken for it is not used
  screen [all | \"words\"]  the same, then the screen as text, its controls and its words (all: the compass's too); or its lines with those words alone
  look a.png \"20 76.806N 23.375E\" 30 m north down 16 at 13 [view]   one line, one picture: the eye put on that world (none: this one) at that latitude and longitude, so high
                    (1.7 m if not said), looking that way (level, north), at that hour; all of it waited for; taken. Each word may be left out, in any order: with no place,
                    from where one is; a spot of the panel's is a place too
  look a.png \"the jumper\" from 20 m left   the same by a thing (\"the gate\", \"the DHD\", a ship): on the ground beside it, looking at it; behind, right, front; none said: from
                    its left front, or round it till nothing stands between
  find \"a lake\"     a place by what it is, the eye put before it, its spot told: a sight (volcano, canyon, peak, glacier, fjord, lake, cave...), a water (sea, shore, lake shore,
                    river 5 m wide), any cover (badlands, bog, mangrove...), the ground now (snow, sand, mud...), a plant or a stone by its world's name (birch, golden
                    avel); steep, flat, nearest, 2 for the second; \"20 a lake\": on world 20; one unknown tells them all
  look a.png \"a birch\" from 8 m   any of these is a place for a look too, all its words in the quotes: \"a river 5 m wide\", \"the nearest snow steep\"
  what [812,300]    what is in the middle of the view, or there: the ship's part, the plant, the stone, the ground's covers, height, slope, water, warmth, and how far
  look a.png ... weather   its weather as it is (else clear, and the clock held: twice the same look is twice the same picture)
  look a.png ... hours 6 13 19 22, or from 5 20 100 m, or round 4   a picture each (in a folder of its name), all on that one sheet with their names
  film a.png 8 every 0.5 [the same words]   so many pictures of one place, so many seconds apart, on one sheet: for what moves
  shot a.png [view] the window's picture, or the view's alone, written in the folder the orders come from
  sheet a.png       the pictures taken since the last sheet, small, side by side, each with its name
  frames [5]        how many frames a second, and the longest, over so many seconds; in a timing alone
  passes [200]      the view as it stands: each pass's time on the card, ms, over so many frames with nothing to wait for; in a timing alone
  world 3000        another world, opened in place (3000,planet-3000-3-moon-3: another of its bodies)
  respawn           the game begun again, as by the pause menu's Respawn: its first world, every ship back by its gate
  go 25.871,41.296 [60]   over that latitude and longitude, so high, m, flying; sat at a jumper's controls, the jumper there with one
  near 3            out in space, so many of its sun's radii from that sun's middle, on the side of the world one is on, in the jumper if one sits in it; then face \"the sun\". The worlds'
                    clock is held; near 3 1: the same a second of play later, to see what moves on that sun
  near \"4b\" 3       the same of any body of its sky, by its name or its end, as here tells them (3 if not said): on its lit side, looking at it, flying freely or in the ship one
                    sits in, at rest; no flight there
  spot \"3000 5.082912N 29.937443E 1.7m h94.2 d12.0 t29561280 foot c47\"   where the developer's panel says a recorded run was: its world opened,
                    the eye put there (up from a seat first), turned so, at that moment, on foot or flying; a figure read wrong is told
  be \"the pilot's seat\"   put there at once, not walked: seated, the engine on, its HUD up; any seat; \"the gate\": on foot before it, from
                    wherever one is (to begin one's own work there; the walk, the ramp, the seats, the DHD are tried by the orders by goal); \"the cave 45\":
                    45 m into the nearest cave drawn, looking on along it (a spot by its mouth first); \"the cave -12\": 12 m before it
  hour 14.5         the hour where one is
  worn 20           what each ship here bears of where it stands (sand, moss, snow), so many minutes on; worn: told alone
  worn off          none of it drawn, on the ships, the gate and its DHD, till worn on: to time it by
  weather off       without its clouds seen from high up (the weather as far as it is built); on: with them, as by itself
  dev off, dev on   the developer's panel and its keys, as a player has the game or as we do
  flare 2 [1]       a flare on the sun, that adds so many times its light at its height, so many minutes of life from now (one is a second); 0: none
  person weight 1 muscle 0.2 height 0.5 old 0 [woman] [fatigues]   the person one plays, of that build (each 0 to 1; what is not named, as the one played), in that
                    set of clothes (uniform, fatigues, plain); alone: as they were
  state page.json   the editor's: its tabs, its pages and its windows as that file keeps them
  ground \"Sand\" [\"Low sun\" \"10 m\" \"A slope\" B]   the editor's Texture Viewer, that kind, all else as those words of its tab's say (a light, a
                    distance, a shape, what is shown, a kind it meets, propositions by their letters, today's): done once it is drawn
  grounds \"Sand\" sand.png [today's B]   that kind by each light, at each distance and shape, today's beside its propositions (or those named), in one
  sound \"Woods\" [\"Dusk\" \"A wind\" \"only Birds\" \"facing 90\"]   the editor's Audio Tuner, on that cover (or \"The world opened\"), all else as those words of
                    its tab's say: what is heard there, layer by layer, and where each sound is, its loudness, its pitches, its checks; no words: as it is
                    now. \"Past a jumper\", \"An owl, in a wood\": the places where one thing is heard. A copy given orders is silent
  sounds woods.png [\"Woods\" \"Dawn\" \"30 s\"]   the same, then a minute of it (or so long) written: its sound (.wav), its picture in time and
                    by pitch, its figures (.txt)
  wormhole \"Earth\" \"Chulak\" \"6.2 s\"   the editor's Wormhole Viewer: that trip held at that moment (or \"-0.4 s\", before one is taken, \"into the water\", \"the stars\", \"the blue bands\", \"all white\",
                    \"out of the water\", \"from 3 s to 5 s\" over and over; none: played), all else as the game has it but for the words of its tab (\"takes 12 s\",
                    \"Half as fast\", \"less motion\", \"Speed 30\"), and at the water \"from behind\", \"looking -40 5\" (to the right, up), \"the eye at 2.6 1.7 -0.5\" (aside, high,
                    before it), \"its streaks #80ccea\"; no words: as it is
  wormholes in.png [\"-0.4 s\" \"the stars\" \"from behind\"]   those moments of it on one sheet, from one start (none named: nine, from half through the water to out of it): each at
                    the gate's water at noon, in low sun and at midnight, the tunnel's once; its other words as wormhole's; then all as it was
  sound             in the game: what is heard now, each sound's loudness and where it is (the first time: it is heard from then on, by no device)
  sounds trip.wav   in the game: all that was heard since the last time, written, and how loud it was
  help              these lines
  stay 10           kept open so many minutes with no order (else it closes by itself after 3), 30 at the most
  close             the program closed: heard at once if it is sent alone, whatever is in hand; the last of a list, done even if one before it goes wrong";

/// The orders as the console offers them: the first word, what comes after it, what it does.
pub fn offered() -> impl Iterator<Item = (&'static str, &'static str, &'static str)> {
    let lines = HELP.lines().filter_map(|l| l.strip_prefix("  ").filter(|l| l.starts_with(|c: char| c.is_ascii_lowercase())));
    let told = lines.filter_map(|l| {
        let (order, does) = l.split_once("  ")?;
        let (word, after) = order.split_once(' ').unwrap_or((order, ""));
        Some((word.trim_end_matches(','), after.trim(), does.trim()))
    });
    // (A list's own, no use to one who plays; and each once.)
    let mut seen = Vec::new();
    told.filter(move |(w, ..)| !["stop", "stay", "close"].contains(w) && !seen.contains(w) && { seen.push(*w); true })
}
