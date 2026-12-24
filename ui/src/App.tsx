// The dashboard window: its own title bar (components/titlebar.tsx) above the Simple view (sections/simple.tsx) or
// the Advanced view (sections/advanced.tsx), plus the Settings and device-details panels. The view and the
// Advanced page picked are remembered.
import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import type { ComponentChildren } from 'preact';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { useDashboard } from './data/api';
import { commands } from './data/bindings';
import { presence, type Dashboard } from './data/lib';
import { TipProvider } from './components/tip';
import { inTauri } from './components/ui';
import { TitleBar, type View } from './components/titlebar';
import { SettingsPanel } from './sections/settings';
import { DeviceDetails } from './sections/details';
import { ReleaseNotesDialog } from './sections/release-notes';
import { SimpleView } from './sections/simple';
import { AdvancedView, PAGES, type Page } from './sections/advanced';

export function App() {
  const q = useDashboard();
  // re-render every minute so "5 min ago" stays true
  const [, tick] = useState(0);
  useEffect(() => {
    const t = setInterval(() => tick((n) => n + 1), 60_000);
    return () => clearInterval(t);
  }, []);

  if (q.isPending) return <Message>Loading…</Message>;
  // a failed refresh keeps the last data on screen (the title bar says so); only without any is the error all there is
  if (!q.data) return <Message error>Could not read the data: {String(q.error)}</Message>;
  return (
    <TipProvider>
      <Dash data={q.data} stale={q.isError} />
    </TipProvider>
  );
}

function Message({ children, error }: { children: ComponentChildren; error?: boolean }) {
  return (
    <div class={`py-32 text-center text-sm ${error ? 'text-rose-600' : 'text-gray-500'}`} data-tauri-drag-region>
      {children}
    </div>
  );
}

const urlOr = (key: string) => new URLSearchParams(location.search).get(key) ?? localStorage.getItem(key);

function Dash({ data, stale }: { data: Dashboard; stale: boolean }) {
  const p = useMemo(() => presence(data), [data]);
  // The window starts hidden (no white flash) with the theme's background. Show it as soon as the dashboard
  // has rendered. (Not requestAnimationFrame: a hidden window hardly runs frames, which delayed this ~1.7 s.)
  useEffect(() => {
    if (!inTauri) return;
    const w = getCurrentWindow();
    setTimeout(() => w.show().then(() => w.setFocus()), 0);
  }, []);
  const now = data.status.generated || Date.now(); // 0 before the first scan
  const [view, setViewState] = useState<View>(() => (urlOr('view') === 'advanced' ? 'advanced' : 'simple'));
  const [page, setPageState] = useState<Page>(() => PAGES.find((x) => x === urlOr('page')) ?? 'overview');
  const [openMac, setOpenMac] = useState<string | null>(null);
  const [settings, setSettings] = useState(new URLSearchParams(location.search).has('settings'));
  // after an update the window opens with what's new, once
  const [notes, setNotes] = useState(data.notesDue);
  useEffect(() => {
    if (data.notesDue && inTauri) void commands.releaseNotesSeen();
  }, []);
  const body = useRef<HTMLDivElement>(null);

  const setView = (v: View) => {
    setViewState(v);
    localStorage.setItem('view', v);
    body.current?.scrollTo({ top: 0 });
  };
  const goPage = (pg: Page) => {
    setView('advanced');
    setPageState(pg);
    localStorage.setItem('page', pg);
    document.getElementById('page')?.scrollTo({ top: 0 });
  };
  const opened = openMac ? data.devices.find((d) => d.mac === openMac) : undefined;

  return (
    <div class="flex h-screen flex-col">
      <TitleBar
        data={data}
        stale={stale}
        view={view}
        onView={setView}
        onSettings={() => setSettings(true)}
        onPill={() => (view === 'simple' ? body.current?.scrollTo({ top: 0, behavior: 'smooth' }) : goPage('alerts'))}
      />
      <div ref={body} class={`relative min-h-0 flex-1 ${view === 'simple' ? 'overflow-y-auto' : 'overflow-hidden'}`}>
        {view === 'simple' ? (
          <SimpleView data={data} p={p} onOpen={setOpenMac} onAdvanced={goPage} />
        ) : (
          <AdvancedView data={data} p={p} page={page} onPage={goPage} onOpen={setOpenMac} />
        )}
      </div>
      {opened && <DeviceDetails d={opened} p={p} now={now} onClose={() => setOpenMac(null)} />}
      {settings && <SettingsPanel data={data} onClose={() => setSettings(false)} onNotes={() => setNotes(true)} />}
      {notes && <ReleaseNotesDialog version={data.version} onClose={() => setNotes(false)} />}
    </div>
  );
}
