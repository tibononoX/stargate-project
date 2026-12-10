// The 3D planet viewer's entry (web/planet3d.html): kept apart from the page, so editing the page hot-reloads it instead of mounting a second root.
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { PlanetViewer } from './PlanetViewer.tsx';

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <PlanetViewer />
  </StrictMode>,
);
