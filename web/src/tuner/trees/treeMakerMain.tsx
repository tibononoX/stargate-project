// The tree maker's entry (web/trees.html): kept apart from the page, so editing the page hot-reloads it instead of mounting a second root.
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { TreeMaker } from './TreeMaker.tsx';

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <TreeMaker />
  </StrictMode>,
);
