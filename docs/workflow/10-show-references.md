# 10. References are kept in one place

Part of [sessions side by side](../WORKFLOW.md).

The owner, 2026-12-25: "Anything that references the show [...] should be saved and tagged accordingly like the frame tiles tool does, in the same folder, so that it can be reused later on and not
lost on session cleanups"; "Whenever I send sessions ref pictures or videos and they use it [...], they should keep those in there, referenced". The folder is the one they chose in the frame tiles: **`F:\Stargate\shows-refs`** (`pictures/`, `clips/`, `tags.json`, `index.json`; its README.md says how).

**What goes there**, as soon as you have it, before you work from it: **every picture or video the owner sends you as a reference**, whatever it shows, the whole file; and, wherever it comes from, a still or a frame of the show or of the films, a photo of a prop, of a set or of a replica, a production drawing, a fan's
model or poster, a clip. **What does not**: our own game's pictures and recordings (a bug shown to you), your crops, sheets and overlays (they go with your folder).

**Look there first**: what you need may be there, tagged by the owner or by a session before you.

```
node F:/devWeb/stargate-react/scripts/showRef.mjs                          the tags, and how many pictures each has
node F:/devWeb/stargate-react/scripts/showRef.mjs --find="Gate, Glyphs"    those with all of them: file, what to look at, where it came from
```

**To keep some**, copied, named and tagged as the frame tiles do; the same picture given twice is kept once, with the tags of both:

```
... showRef.mjs --who=<you> --tags="Gate, Chevron, Replica" --source="<a link, whose photo, the owner on what day>" --note="<what to look at>" [--name="replica front"] <files>
... showRef.mjs --who=<you> --tags="Wormhole" --source="the owner, 2026-12-25" --note="..." --name="through the water" <a video>      the video, in clips/
... showRef.mjs --who=<you> --tags="Wormhole, SG1" --at=12.5,1:03.2 --note="..." <a video on this computer>      those frames, the video's path and time with them
```

- **Tags**: those there are first (the subject, then the side seen or the part); a new one only for a subject none names. `Replica`, `Fan model`, `Production` and `Set piece` say what may be measured.
- **The note** says what it is good for, and the owner's word on it ("not accurate", "angles only"): the next session has not heard it.
- **A video the owner sends is kept whole**, copied (theirs stays where it is), and the frames you worked from beside it, by `--at`: one a thing shown, not every frame, the disk is short of room.
  Of a whole episode or film on this computer, the frames alone.
- **Referenced**: the page that says what you took from it (the plan, the look's rules) names its file or its tags, so that the next one finds it.
- **Something missing** is asked of the owner there: `--ask="<the tag>" --about="<what to find, and why>"`, amber in the frame tiles until a picture has it.
- Never by hand in the two lists: the script holds them for one session at a time. **Never any of it in the repository, which is public**: a doc names the file or the tags, never shows the picture.

## What is said, and when

There are English subtitles for every episode: SG-1, Atlantis and half of Universe's first season have them in the owner's videos; the other thirty of Universe were found online (the owner's yes, 2027-01-01) and fitted to the videos, to a second or so. The three films have none yet. This tells which lines say a thing, each with its moment, so that a still is taken there at once (`showRef.mjs --at`):

```
node F:/devWeb/stargate-react/scripts/showSubs.mjs --find="chaapa-ai" "<a video, or a folder of them>"
```

- A video is read once, in some 1.2 seconds, and its lines kept in `F:/Stargate/shows-subs`; after that they are read from there.
- **Shorter than the transcripts** the lore is made from (some 20 to 40 % fewer words on four episodes), and they seldom say who speaks: good for a name, a doubtful line or a moment, not for what happens.
- They are not ours: **never a line of them in the repository**.
- Stargate Origins is not canon ([the lore](../LORE.md)): the script never reads it.
