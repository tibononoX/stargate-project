// The camera match's entry (web/match.html): kept apart from the page, so editing the page hot-reloads it instead of mounting a second root.
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { CameraMatch } from './CameraMatch.tsx';

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <CameraMatch />
  </StrictMode>,
);
