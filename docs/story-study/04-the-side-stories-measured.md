# How the standalone stories are written, 04: each measured, and how to read more

A part of [STORY_STUDY.md](../STORY_STUDY.md), its index. Saved on 2026-12-23 from the session that read them, before it was closed.

## The 68 side stories measured

For pacing missions. Counted by a script from scene headings and speakers, so approximate (teasers not told apart): how many scenes / the share of the text at the base, % / who
talks most, % of the lines. Their totals are in [01](01-the-engine-clues-and-blame.md), section 2.

- S1: Emancipation 28/0 Carter 19 · The Broca Divide 36/43 Fraiser 23 · The First Commandment 25/0 Hanson 24 · Cold Lazarus 32/48 Carter 24 · The Nox 41/9 Jack 30 ·
  Brief Candle 33/12 Jack 29 · Thor's Hammer 32/9 Daniel 22, Kendra 21 · The Torment of Tantalus 45/47 Daniel 33 · Fire and Water 35/41 Daniel 31 · Singularity 50/49 Carter 36 ·
  Cor-ai 27/10 Daniel 25, Jack 25 · Enigma 35/49 Carter 19, Narim 16 · Solitudes 32/45 Carter 33 · Tin Man 12/35 Harlan 38 · There But for the Grace of God 38/93 Daniel 36
- S2: Prisoners 31/39 Jack 20, Linea 17 · The Gamekeeper 18/24 the Keeper 22 · Need 28/14 Daniel 36, Shyla 23 · Thor's Chariot 34/13 Daniel 32 · Message in a Bottle 29/72
  Carter 33 · Bane 67/56 Carter 18 · Spirits 19/60 Carter 18, Tonane 16 · Touchstone 33/49 Hammond 21, Jack 21 · The Fifth Race 45/83 Daniel 31 · A Matter of Time 52/77
  Carter 36 · One False Step 46/40 Daniel 29
- S3: Legacy 22/73 Daniel 30 · Learning Curve 33/78 Jack 18, Kalan 17 · Deadman Switch 26/0 Aris Boch 44 · Demons 31/0 Jack 26 · Rules of Engagement 26/29 Jack 26, Rogers 23 ·
  Past and Present 32/61 Ke'ra 28 · Urgo 25/83 Urgo 29 · A Hundred Days 48/27 Carter 25, Laira 20 · New Ground 41/14 Nyan 28 · Crystal Skull 28/69 Daniel 25
- S4: The Other Side 32/28 Alar 36 · Window of Opportunity 58/59 Daniel 29, Jack 27 · The First Ones 32/9 Daniel 37 (59 % of it without words) · Scorched Earth 34/18
  Daniel 29, Lotan 20 · Beneath the Surface 38/13 Brenna 16 · The Light 35/53 Jack 27 · Prodigy 46/10 Carter 35
- S5: The Fifth Man 39/58 Simmons 18 · Red Sky 33/12 Jack 27 · Beast of Burden 23/8 Daniel 35, Burrock 28 · The Tomb 40/29 Jack 25, Daniel 24 · 2001 28/46 Daniel 19 ·
  The Sentinel 56/22 Jack 19, Grieves 15
- S6: Shadow Play 30/40 Jonas 22, Kieran 19 · The Other Guys 62/15 Felger 32, Coombs 20 · Allegiance 18/0 Jack 27 · Cure 44/4 Dollen 20 · Paradise Lost 28/26 Maybourne 38 ·
  Metamorphosis 29/28 Jack 25 · Forsaken 33/17 Corso 26 · Memento 38/3 Ashwan 17
- S7 and S8: Revisions 37/35 Carter 34 · Lifeboat 23/70 Fraiser 27 · Enemy Mine 41/19 Daniel 47 · Birthright 39/20 Ishta 26 · Icon 45/35 Daniel 21, Kane 17 ·
  It's Good to Be King 50/3 Maybourne 33
- S9 and S10: Babylon 46/22 Mitchell 30, Jolan 18 · Collateral Damage 52/9 Mitchell 21 · The Scourge 63/28 Mitchell 18 · Morpheus 51/40 Daniel 20, Vala 19 · Bad Guys 88/28 Mitchell 25

## How to read the transcripts again

In a browser opened on https://stargate.fandom.com/wiki/Category:SG-1_episode_transcripts, call the wiki's own API from the page:
`/api.php?action=query&format=json&prop=revisions&rvprop=content&rvslots=main&titles=<Title>/Transcript`, four titles a call, 1.2 s between calls. The page's name is the
episode's title, but seven take " (episode)" before "/Transcript": Thor's Hammer, Cor-ai, Touchstone, Urgo, 2001, Lifeboat, Babylon. Take out the templates, links, tags and entities: one is
then 25 to 51 KB, the 68 some 2.5 million characters, several times what a session can hold: write each batch's notes down before reading the next.

**Copyrighted**: never in the repository, never quoted; our own words only.
