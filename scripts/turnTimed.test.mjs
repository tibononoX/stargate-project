import { expect, test } from 'vitest';
import { asksFrames } from './turnTimed.mjs';

test('an ordinary turn that asks for frame figures is known by its words, or by the order it gives', () => {
  for (const said of ['Whether the game is slower, frames a second by the gate; 40 s', 'The frame rate over the sea', "The jumper's frame times, before and now", 'What the grass takes, ms a frame', 'fps by the gate']) expect(asksFrames(said, 'bash look.sh', ''), said).toBeTruthy();
  for (const order of ["O+=('frames 3' 'key F9')", 'node drive.mjs x "frames 5"', 'wait settled\nframes 5\nhere']) expect(asksFrames('The sea looked at', 'bash look.sh', order), order).toMatch(/^frames \d$/);
});

test('other jobs are left alone, though they speak of time, speed or frames', () => {
  for (const said of [undefined, 'From a planet to its moon by ship, each frame compared; 4 min', 'less work each frame: checked that it builds; 8 min', "The jumper's speed as it slows for hover", 'how long choosing the land takes now; 30 s', "The timings' own page"]) expect(asksFrames(said, 'bash look.sh', ''), said).toBe(undefined);
  for (const text of ['ffmpeg -frames:v 1 a.png', 'desk.exe --time=2 --shot=a', 'const frames = 5', '# some frames 5 by 5', 'ffmpeg -vf fps=30']) expect(asksFrames('The sea looked at', 'bash look.sh', text), text).toBe(undefined);
});
