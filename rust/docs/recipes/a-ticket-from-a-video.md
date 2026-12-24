# A ticket from a video

The owner records a run and says what is wrong in it. With the developer's panel open (F3, at the bottom left; [the screens](../systems/screens.md)) any frame tells enough to be there again.

1. The frame: `ffmpeg -ss 42 -i <video> -frames:v 1 out/frame.png`, then its panel alone, larger. Read its last group, "To come back": the build, the run and its second, the spot's two lines.
2. **The run's log first**, if it is still there: `logs/runs/<run>.jsonl` in the worktree that was played (`rust-conversion`, most often). It holds all of it, twice a second, the jumper, its speed's way and one's seat with it:
   `--from-run=<run>:<second>` starts there. A folder keeps the last twenty runs: copy that one beside the ticket (`--file=`) as you open it.
3. **Else the spot**, typed as it is read, in any order, capitals no matter:
   `node tools/drive.mjs <folder> 'spot "3000 5.082912N 29.937443E 1.7m h94.2 d12.0 t29561280 foot c47"' 'wait settled' 'shot again.png'`, or `--spot="…"` as a copy is opened ([driving an open copy](driving-an-open-copy.md)).
   Its last word is a check of the others: a figure read wrong is refused. Look again at 3 and 8, 5 and 6, 1 and 7.
4. Put your picture beside the frame. The same place and not the same fault: look at the build (`+`: with changes no commit has), and at "Now" and "Frames" on the frame: what was still loading, what frame was late.
5. A mark the owner left (F12) is in the log: search it for `"spot"`, which is on the marks' lines alone (`"mark"` is one of the card's passes too).
6. The ticket: `scripts/issue.mjs … open`, its text with the video's name and time, the spot, the build, and what was wrong in the owner's words; the frame as its picture.

What the spot does not bring back: the jumper and the seat (the eye flies there instead), a menu open, what the gate was doing. The log has the first two and the screen; the gate is dialled again (`dial`).
