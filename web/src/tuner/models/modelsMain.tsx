// The 3D model viewer's entry (web/models.html): kept apart from the page, so editing the page hot-reloads it instead of mounting a
// second root.
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { ModelViewer } from './ModelViewer.tsx';

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <ModelViewer />
  </StrictMode>,
);
