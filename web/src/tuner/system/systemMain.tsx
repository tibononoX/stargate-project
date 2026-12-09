// The star system viewer's entry (web/system.html): kept apart from the page, so editing the page hot-reloads it instead of mounting a second root.
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { SystemViewer } from './SystemViewer.tsx';

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <SystemViewer />
  </StrictMode>,
);
