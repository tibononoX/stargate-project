// The galaxy explorer's entry (web/galaxy.html): kept apart from the page, so editing the page hot-reloads it instead
// of mounting a second root.
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { GalaxyExplorer } from './galaxy/GalaxyExplorer.tsx';

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <GalaxyExplorer />
  </StrictMode>,
);
