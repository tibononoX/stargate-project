# 10. What shows the show is kept in one place

Part of [sessions side by side](../WORKFLOW.md).

The owner, 2026-12-25: "Anything that references the show [...] should be saved and tagged accordingly like the frame tiles tool does, in the same folder, so that it can be reused later on and not
lost on session cleanups". The folder is the one they chose in the frame tiles: **`F:\Stargate\shows-refs`** (`pictures/`, `clips/`, `tags.json`, `index.json`; its README.md says how).

**What goes there**, as soon as you have it, before you work from it: a still or a frame of the show or of the films, a photo of a prop, of a set or of a replica, a production drawing, a fan's
model or poster, a clip; whether the owner sent it, you found it, or you took it out of a video. **What does not**: our own game's pictures, your crops, sheets and overlays (they go with your folder).

**Look there first**: what you need may be there, tagged by the owner or by a session before you.

```
node F:/devWeb/stargate-react/scripts/showRef.mjs                          the tags, and how many pictures each has
node F:/devWeb/stargate-react/scripts/showRef.mjs --find="Gate, Glyphs"    those with all of them: file, what to look at, where it came from
```

**To keep some**, copied, named and tagged as the frame tiles do; the same picture given twice is kept once, with the tags of both:

```
... showRef.mjs --who=<you> --tags="Gate, Chevron, Replica" --source="<a link, whose photo, the owner on what day>" --note="<what to look at>" [--name="replica front"] <files>
... showRef.mjs --who=<you> --tags="Wormhole, SG1" --at=12.5,1:03.2 --note="..." <a video on this computer>      those frames, the video's path and time with them
```

- **Tags**: those there are first (the subject, then the side seen or the part); a new one only for a subject none names. `Replica`, `Fan model`, `Production` and `Set piece` say what may be measured.
- **The note** says what it is good for, and the owner's word on it ("not accurate", "angles only"): the next session has not heard it.
- **A video of the owner's own folders stays where it is**: keep the frames that count. Only a clip that would go with your folder is copied (given as a file, it goes in `clips/`).
- **One picture a thing shown**, not every frame of it: the disk is short of room.
- **Something missing** is asked of the owner there: `--ask="<the tag>" --about="<what to find, and why>"`, amber in the frame tiles until a picture has it.
- Never by hand in the two lists: the script holds them for one session at a time. **Never any of it in the repository, which is public**: a doc names the tags, never shows the picture.
