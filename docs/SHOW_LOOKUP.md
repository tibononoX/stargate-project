# Look something up in the show

The owner, 2027-01-01: "a rule to tell all sessions that they can do that when they need informations about the show"; "make sure it's efficient and not token hungry". **Look it up, never from memory**, and say its
episode: 4.05 is SG-1's season 4, episode 5; Atl 1.01 Atlantis; Uni 2.12 Universe.

Stop at the first that answers:

| | You want | Look in |
|---|---|---|
| 1 | A fact: who, what, how it works | `grep -rhn "Tel'tak" docs/lore \| cut -c1-400`: [the lore](LORE.md), each fact with its episode. Never a volume whole |
| 2 | How gates, worlds, ships, ruins behave | The one part of [SHOW_STUDY](SHOW_STUDY.md) its index names |
| 3 | A line, a name's spelling, the moment it is said | The subtitles, below |
| 4 | How a thing looks | `scripts/showRef.mjs --find="<tags>"` ([references](workflow/10-show-references.md)); else a still, below |
| 5 | Who says it, what is done | The transcript, below: the dearest, last |

A fact our docs lacked goes in them, in [the lore's shape](LORE.md), or in a note to `doc`: nobody looks for it twice.

## The subtitles

English, every episode of the three series, in `F:/Stargate/shows-subs`. Two seconds, no turn.

```
node F:/devWeb/stargate-react/scripts/showSubs.mjs --find="chaapa-?ai"                every episode: its mark, the minute, the line
... --find="ring platform" --in="Atl" --around=3                                      one show ("SG-1", "Atl", "Uni"), season ("4") or episode, with the lines round it
... --in="4.05" --at=23:12                                                            what is said within a minute of it, and where the video is
```

- **40 lines at most are told**, then how many there are and where most. Ask for more words or one episode rather than `--all`: "gate" whole is 75,000 tokens, an episode 9,000.
- `--find` is a regular expression, capitals or not. Nothing found: a shorter piece of the word, which may be spelt otherwise or cut between two lines.
- Some 20 to 40 % fewer words than the transcripts, and seldom who speaks: for a name, a line, a moment; not for what happens.
- The moment is exact; from Uni 1.11 on, to a second or so, but some seconds in 1.11 (minutes 24 to 28) and 1.13 (the first four).
- The three films have none. Stargate Origins is not canon: never read.
- A new video: give its path, it is read once, then kept.

## A still at that moment

`node F:/devWeb/stargate-react/scripts/showRef.mjs --who=<you> --tags="<those there are>" --at=23:12 --note="<what to look at>" "<the video>"`: kept and tagged in the owner's folder. Look at one; what is spoken of may be shown some seconds away.

## The transcripts

The [Stargate Wiki](https://stargate.fandom.com/wiki/Category:SG-1_episode_transcripts)'s, for every episode and the films, at `<title>/Transcript`; by fans, by ear. One is 25 to 50 KB, some 10,000 tokens: have a helper read it and answer your one
question, or [take it by its API](story-study/04-the-side-stories-measured.md#how-to-read-the-transcripts-again) to a file and search that.

## Never in the repository, which is public

No line of the subtitles, no passage of a transcript, no picture: our own words, the episode, the file's name.
