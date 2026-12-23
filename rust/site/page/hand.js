// One of the game's other threads in a page (docs/systems/the-page.md): a Worker on the same memory and the same code, told so by page.js; it says it is
// up, then does the game's jobs to the end.
import init, { live } from './site.js';

onmessage = async ({ data }) => {
  await init(data);
  postMessage('up');
  live();
};
