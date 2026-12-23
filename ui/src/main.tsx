// Entry point of the window: starts the data layer (TanStack Query) and draws the app. URL options for the browser
// preview (?view=, ?page=, ?theme=, ?settings=1, ?update=1, ?notes=1, ?open=N, ?y=N) are explained in docs/DEBUGGING.md.
import { render } from 'preact';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { App } from './App';
import './style.css';

const client = new QueryClient({ defaultOptions: { queries: { staleTime: 30_000, refetchOnWindowFocus: true } } });

render(
  <QueryClientProvider client={client}>
    <App />
  </QueryClientProvider>,
  document.getElementById('app')!,
);

// An app, not a browser tab (the release build only, so the page can still be inspected while developing):
// no browser right-click menu except on text you can copy, and none of the browser's own shortcuts
// (reload, print, find, save, view source, caret browsing).
if (import.meta.env.PROD) {
  addEventListener('contextmenu', (e) => {
    const t = e.target as HTMLElement;
    if (!t.closest('input, textarea, .selectable') || !getSelection()?.toString()) e.preventDefault();
  });
  addEventListener('keydown', (e) => {
    const k = e.key.toLowerCase();
    const ctrl = e.ctrlKey || e.metaKey;
    if (
      k === 'f5' ||
      k === 'f3' ||
      k === 'f7' ||
      k === 'f12' ||
      (ctrl && ['r', 'p', 'f', 'g', 's', 'u', 'j', 'h', 'o'].includes(k)) ||
      (ctrl && e.shiftKey && ['i', 'c', 'r'].includes(k))
    )
      e.preventDefault();
  });
}

// Development only: ?y=1800 scrolls, ?open=6 opens a device's details, for design screenshots.
if (import.meta.env.DEV) {
  const q = new URLSearchParams(location.search);
  if (q.get('theme')) import('./data/lib').then((l) => l.applyTheme(q.get('theme') as 'light' | 'dark'));
  setTimeout(() => {
    if (q.get('open'))
      (document.querySelectorAll('tbody tr.cursor-pointer')[Number(q.get('open'))] as HTMLElement | undefined)?.click();
    if (q.get('y')) document.querySelector('#page, .overflow-y-auto')?.scrollTo(0, Number(q.get('y')));
  }, 1500);
}
