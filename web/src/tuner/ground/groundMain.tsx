// The ground textures' viewer's entry (web/ground.html): kept apart from the page, so editing the page hot-reloads it instead of mounting a
// second root.
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { GroundViewer } from './GroundViewer.tsx';

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <GroundViewer />
  </StrictMode>,
);
