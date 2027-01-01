# 21.13 Spoken voices, and sounds from a description: VoiceStudio

2027-01-01, the owner, of <https://github.com/debpalash/VoiceStudio>: "Have a look into that and note somewhere if we can use it later on". Read that day: its pages and its models' pages.
**Not installed, not heard, not tried.** Nothing is begun.

**In short: yes, as a tool on our own machine that makes sound files ahead. Never as a part of the game, and not with the voice model it comes with.**

## What it is

A free desktop program (Windows, Mac, Linux) that runs speech models on one's own computer: a voice made from a description ("an old man, slow, hoarse"), a voice copied from a recording,
text read aloud, dubbing, speech written down; also sound effects and music from a description. It can be driven by orders (HTTP on port 3900, and MCP, so a session could use it).
Version 0.6.4, still a beta at the time; changed nearly every day.

## What it could give us

| For | Worth |
|---|---|
| **People who speak**: the missions' people, a radio in the ear, a base's loudspeaker, a teacher at the start | **The real use.** The game has no speech at all, and nothing else we have makes any. Waits for the missions to be chosen ([the backlog](../../backlog/04-from-the-older-sessions.md)) |
| Trying a mission's lines aloud before any is settled | Good: a line changed is a file made again, in the same voice (a voice is kept with its seed) |
| The words of a video of the game, in French or English | Good, and no risk to the game |
| Sounds of nature or machines from a description (its MOSS-SoundEffect) | Doubtful: one channel, 30 s at most, and we have rules for these that follow the weather and never loop. At most a single odd sound |
| The gate, the DHD, the ships | **No**: the owner wants them as the show's recordings have them |
| Music (its ACE Music) | No: no music for now (the owner's choice), and its terms bind commercial use, hosting and training |

## Terms: the program's, and each model's

- **The program is AGPL-3.0.** Used as a tool it puts nothing on the files it makes. Its code never goes in our game or our server: that would put ours under the same terms.
- **The voice model it starts with, OmniVoice, is for non-commercial use only** (CC BY-NC). Not for us: our repository is public and holds CC0 and public domain files alone
  ([choice 3](07-risks-ear-choices.md#the-owners-choices)).
- **Models free enough**, by their own pages (Apache-2.0):

| Model | What it does | Needs |
|---|---|---|
| VoxCPM2 | **The one to try first**: voices from a description, 30 languages, 48 kHz as our mixer | some 8 GB of the card's memory |
| MOSS-TTS, CosyVoice 3, KittenTTS | Others to hear beside it; KittenTTS the smallest | not looked up |
| MOSS-SoundEffect 2.0 | Sounds from a description | some 11 GB of the card's memory, 22 GB of disk |

- A model's terms say nothing sure of who owns a made voice. To settle before the first file goes in the repository: whether made speech stands beside CC0 files there, and how it is credited.

## Rules if we use it

- **Never a copy of a real person's voice**, the show's actors first of all: voices made from a description only. (Our friends' own, if they ask for it themselves.)
- The program can put an unheard mark in what it makes, saying a machine made it: leave it on, and say so in the credits.
- Files made ahead, one channel, dry: the game adds the place, the radio, the distance, as for any sound. Speech has its own weight to agree on: the 10 MB are nature's.
- Its statistics and its error reports stay off until one says yes: say no.

## Before a first try

- **The owner's yes**: it is a download and an install. Some 10 GB for the program and its first model, more for each other model.
- **Room on the disks**: F: had 45 GB left that day, C: 80.
- **The card can do it** (RTX 4060 Ti, 16 GB), but not beside a game being timed: a turn, as any heavy work.
- The try itself, an hour or two: ten lines of one mission, three voices from descriptions, in English and in French, by VoxCPM2 and one other; the owner hears them and says whether it is good enough.

Waits on: a mission that needs voices, or the owner's word.

Read: its README, licence notice, features, privacy, MCP, sound effects and music pages; the model pages of VoxCPM2 and MOSS-SoundEffect 2.0, and the licence tags alone of the others, on huggingface.co.
