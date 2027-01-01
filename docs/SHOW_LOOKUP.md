# Look something up in the show

For every session that needs to know something of Stargate: what was said, how a thing works, how it looks, what a name is. Asked for by the owner on 2027-01-01: "Have a doc for that and a rule to tell
all sessions that they can do that when they need informations about the show". **Look it up, never tell it from memory**; and say where it is from, by its episode: 4.05 is SG-1's season 4, episode 5; Atl 1.01 Atlantis; Uni 2.12 Universe.

## Where to look, in this order

| You want | Look in |
|---|---|
| A fact: who, what, when, how it works | [The lore](LORE.md), our encyclopedia, each fact with its episode: `grep -rn "Tel'tak" docs/lore` |
| How the gate, the worlds, the ships, the ruins behave, by subject | [SHOW_STUDY](SHOW_STUDY.md): all of it read, each fact with its episode |
| **A line, a word, a name's spelling, the moment it is said** | The subtitles, below: every episode, in two seconds |
| How a thing looks | The owner's folder of pictures first, `scripts/showRef.mjs` ([references](workflow/10-show-references.md)); else a still from the video, below |
| Who says it, what is seen and done, a scene whole | The episode's transcript, below |

What you find and our docs lack goes in them: a fact in the lore's volume, in its one shape ([how](LORE.md)), or a note to `doc`.

## The subtitles: what is said, and when

English, for every episode of SG-1, Atlantis and Universe, in `F:/Stargate/shows-subs`. No video is opened and no turn is needed.

```
node F:/devWeb/stargate-react/scripts/showSubs.mjs --find="chaapa-?ai"                           in every episode: its mark, the moment, the line
node F:/devWeb/stargate-react/scripts/showSubs.mjs --find="ring platform" --in="Atl" --around=3  in one show ("SG-1", "Atl", "Uni"), with three lines before and after
node F:/devWeb/stargate-react/scripts/showSubs.mjs --in="4.05"                                   one episode whole ("4": the season), and where its video is
```

- `--find` is a regular expression, capitals or not. A word may be spelt another way than ours, or cut between two lines: try a short piece of it.
- **Fewer words than the transcripts**, some 20 to 40 %, and seldom who speaks: good for a name, a doubtful line or a moment, not for what happens. A word not found in them may still be in the episode.
- **The moments** are exact where the lines come from the owner's videos: SG-1, Atlantis, and Universe to 1.10. From Uni 1.11 on they were found online and fitted to the videos, to a second or so; some seconds in the
  middle of 1.11 (minutes 24 to 28) and the first four minutes of 1.13.
- **The three films have none**: their transcripts alone. Stargate Origins is not canon ([the lore](LORE.md)): never read.
- A new video is read once by giving its path (`showSubs.mjs "<a video or a folder>"`), then kept.

## A still, at that moment

`--in` of one episode ends with the path of its video. With the moment, the still goes straight into the owner's folder, tagged ([how to tag](workflow/10-show-references.md)):

```
node F:/devWeb/stargate-react/scripts/showRef.mjs --who=<you> --tags="<those there are>" --at=23:12 --note="<what to look at>" "<the video>"
```

The line is said at that moment; what you want to see may be some seconds before or after: take two or three, look, and keep the good one.

## The transcripts: who says it, and what is seen

On the Stargate Wiki, for every episode and the three films: [SG-1](https://stargate.fandom.com/wiki/Category:SG-1_episode_transcripts), and the same for the others. An episode's is at `<its title>/Transcript`; [how to read
several](story-study/04-the-side-stories-measured.md#how-to-read-the-transcripts-again). Written by fans, by ear: names are spelt several ways, and each is 25 to 50 KB: read the part you need. Find the episode by the subtitles first.

## What never goes in the repository

It is public. **Neither a line of the subtitles, nor a passage of a transcript, nor a picture**: our own words, the episode, and the name of the file in the owner's folder.
