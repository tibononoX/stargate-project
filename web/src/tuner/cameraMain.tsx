// The rising camera's entry (web/camera.html): kept apart from the page, so editing the page hot-reloads it instead of mounting a second root. Its planet is
// made first, in a worker (camera/globe.ts planetReady, camera/mapWorker.ts): the trial, which works out its land from it, only once it is there.
import { createRoot } from 'react-dom/client';
import { playLog } from './camera/debugLog.ts';
import { askGalaxySky } from './camera/galaxySky.ts';
import { planetReady } from './camera/globe.ts';
import { endMaps } from './camera/mapClient.ts';
import { GATE, SYSTEM_SEED } from './camera/planet.ts';
import { voyages } from './camera/voyage.ts';
import { isFirefox, NoFirefox } from './camera/firefox.tsx';

const page = document.getElementById('root')!;
// (Its errors noted with where in the page they were, while the debug panel is on: debugLog.ts. An uncaught one takes the whole page down, its panels and
// its HUD with it; told as React would have told it.)
const root = createRoot(page, {
  onUncaughtError: (error, info) => {
    playLog?.error('react, uncaught', error, info.componentStack);
    reportError(error);
  },
  onCaughtError: (error, info) => {
    playLog?.error('react, caught', error, info.componentStack);
    console.error(error);
  },
});
// (As one leaves through the gate: this world taken down, the next one in a frame of the page round them, under the tunnel: camera/voyage.ts.)
voyages().leave = () => {
  const canvases = [...page.querySelectorAll('canvas')];
  root.unmount();
  endMaps();
  // (Its graphics card's memory given back at once, for the next.)
  for (const c of canvases) c.getContext('webgl2')?.getExtension('WEBGL_lose_context')?.loseContext();
};
// (Not in Firefox, for now: a page saying so, and nothing made.)
if (isFirefox(navigator.userAgent)) root.render(<NoFirefox />);
else start();

function start() {
  root.render(<p style={{ margin: 0, padding: '40vh 0', textAlign: 'center', font: "15px 'Exo 2', sans-serif", color: 'rgb(200, 196, 190)', background: 'rgb(12, 12, 14)', minHeight: '100vh', boxSizing: 'border-box' }}>Making the planet…</p>);
  // (Its sky's stars made aside meanwhile: galaxySky.ts.)
  askGalaxySky({ seed: SYSTEM_SEED, address: GATE.address });
  void (async () => {
    // (?levels=0: the planet's map without its finer levels, to compare.)
    await planetReady(new URLSearchParams(location.search).get('levels') !== '0');
    const { CameraTrial } = await import('./camera/CameraTrial.tsx');
    root.render(<CameraTrial />);
  })();
}
