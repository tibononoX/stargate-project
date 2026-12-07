// The two gates' entry (web/gate.html): kept apart from the page, so editing the page hot-reloads it instead of mounting a
// second root.
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { GateTool } from './GateTool.tsx';

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <GateTool />
  </StrictMode>,
);
