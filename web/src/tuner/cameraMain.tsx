// The rising camera's entry (web/camera.html): kept apart from the page, so editing the page hot-reloads it instead of mounting a second root. Its planet is
// made first, in a worker (camera/globe.ts planetReady, camera/mapWorker.ts): the trial, which works out its land from it, only once it is there.
import { createRoot } from 'react-dom/client';
import { planetReady } from './camera/globe.ts';

const root = createRoot(document.getElementById('root')!);
root.render(<p style={{ margin: 0, padding: '40vh 0', textAlign: 'center', font: "15px 'Exo 2', sans-serif", color: 'rgb(200, 196, 190)', background: 'rgb(12, 12, 14)', minHeight: '100vh', boxSizing: 'border-box' }}>Making the planet…</p>);
void (async () => {
  // (?levels=0: the planet's map without its finer levels, to compare.)
  await planetReady(new URLSearchParams(location.search).get('levels') !== '0');
  const { CameraTrial } = await import('./camera/CameraTrial.tsx');
  root.render(<CameraTrial />);
})();
