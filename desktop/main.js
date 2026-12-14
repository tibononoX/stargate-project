// The desktop app (desktop/): two builds of one code. "Stargate 3D" (site.js) shows the site's 3D game; "Stargate 3D Dev"
// (dev.js) finds the dev servers the sessions run on this machine and switches between them. Which one it is: the build's
// name (npm run pack / pack:dev), or --dev from the sources (npm run dev).

import { app } from 'electron';
import path from 'node:path';

// The graphics card's compiled programs kept on disk between starts: 64 MB, not Chromium's 6, which the 3D's biggest
// program doesn't fit in (measured 2026-12-11 on the RTX 4060 Ti, Direct3D 11: its link 6.3 s at every start with the
// default, 2.2 s from the second start with this; all the page's programs ready in 5.3 s instead of 9).
app.commandLine.appendSwitch('gpu-program-cache-size-kb', '65536');

const exe = path.basename(process.execPath, path.extname(process.execPath));
const dev = process.argv.includes('--dev') || exe.endsWith(' Dev');
await import(dev ? './dev.js' : './site.js');
