// The window's own title bar (the native frame is off, see src-tauri/src/window.rs): the logo and name, a status
// pill, the Simple/Advanced switch, Scan now, Update ready, Settings, then minimize, maximize and close flush in the
// top-right corner. The empty parts drag the window; double-clicking them maximizes it.
import { useEffect, useState } from 'preact/hooks';
import type { ComponentChildren } from 'preact';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { useScanNow } from '../data/api';
import { ago, type Dashboard } from '../data/lib';
import { needsLook, netName, thingsText } from '../data/status';
import { Icon } from './icons';
import { Logo } from './logo';
import { inTauri } from './ui';

export type View = 'simple' | 'advanced';

/** Height of the bar; the side panels (Settings, device details) open below it. */
export const BAR_H = 'h-10';

export function TitleBar({
  data,
  stale,
  view,
  onView,
  onSettings,
  onPill,
}: {
  data: Dashboard;
  /** The latest refresh failed, so `data` is from before it. */
  stale: boolean;
  view: View;
  onView: (v: View) => void;
  onSettings: () => void;
  onPill: () => void;
}) {
  const scan = useScanNow();
  const busy = data.scanning || scan.isPending;
  const n = needsLook(data);
  return (
    <header
      data-tauri-drag-region
      class={`${BAR_H} relative z-50 flex shrink-0 items-stretch border-b border-gray-200 bg-white pl-3.5 dark:border-neutral-800 dark:bg-neutral-900`}
    >
      <div data-tauri-drag-region class="flex items-center gap-2.5 text-[15px] font-semibold whitespace-nowrap">
        <Logo class="pointer-events-none size-6" />
        <span data-tauri-drag-region>Porchlight</span>
      </div>
      <Pill busy={busy} n={n} data={data} stale={stale} onClick={onPill} />
      <div data-tauri-drag-region class="min-w-4 flex-1" />
      <div class="flex items-center gap-2 pr-2.5">
        <Segmented view={view} onView={onView} />
        <BarButton onClick={() => scan.mutate()} disabled={busy}>
          <Icon name="refresh" class={`size-[15px] ${busy ? 'spin' : ''}`} />
          {busy ? 'Scanning' : 'Scan now'}
        </BarButton>
        {data.update && (
          <button
            class="inline-flex h-7 items-center gap-1.5 rounded-md bg-brand-50 px-3 text-[13px] font-semibold text-brand-700 transition-colors hover:bg-brand-100 dark:bg-brand-500/15 dark:text-brand-300 dark:hover:bg-brand-500/25"
            title={`Porchlight ${data.update.version} is ready to install`}
            onClick={onSettings}
          >
            <Icon name="download" class="size-[15px]" />
            Update ready
          </button>
        )}
        <button
          class="grid size-7 place-items-center rounded-md text-gray-500 transition-colors hover:bg-gray-100 hover:text-gray-800 dark:text-neutral-400 dark:hover:bg-neutral-800 dark:hover:text-neutral-100"
          aria-label="Settings"
          title="Settings"
          onClick={onSettings}
        >
          <Icon name="gear" class="size-[17px]" />
        </button>
      </div>
      <WindowButtons />
    </header>
  );
}

function Pill({
  busy,
  n,
  data,
  stale,
  onClick,
}: {
  busy: boolean;
  n: number;
  data: Dashboard;
  stale: boolean;
  onClick: () => void;
}) {
  const t = data.status.generated;
  const failed = stale || !!data.status.scanError;
  const base =
    'ml-3.5 inline-flex min-w-0 items-center gap-2 self-center rounded-full border py-0.5 pr-3 pl-2.5 text-[12.5px] whitespace-nowrap';
  if (n && !busy && !stale)
    return (
      <button
        class={`${base} border-rose-200 bg-rose-50 font-medium text-rose-700 transition-colors hover:bg-rose-100 dark:border-rose-900/60 dark:bg-rose-950/40 dark:text-rose-300 dark:hover:bg-rose-950/70`}
        onClick={onClick}
      >
        <i class="size-[7px] shrink-0 rounded-full bg-rose-600 ring-3 ring-rose-600/15 dark:bg-rose-400" />
        <span class="truncate">{thingsText(n)}</span>
      </button>
    );
  return (
    <span
      data-tauri-drag-region
      class={`${base} border-gray-200 text-gray-500 dark:border-neutral-800 dark:text-neutral-400`}
    >
      <i
        class={`size-[7px] shrink-0 rounded-full ${busy ? 'pulse bg-brand-500 ring-3 ring-brand-500/20' : failed ? 'bg-amber-500 ring-3 ring-amber-500/15' : 'bg-good ring-3 ring-good/15'}`}
      />
      <span data-tauri-drag-region class="truncate">
        {busy
          ? `Scanning ${netName(data)}…`
          : stale
            ? `Couldn't refresh${t ? ` · last check ${ago(t)}` : ''}`
            : failed
              ? "The last scan didn't work"
              : t
                ? `Watching ${netName(data)} · ${ago(t)}`
                : `Watching ${netName(data)}`}
      </span>
    </span>
  );
}

function Segmented({ view, onView }: { view: View; onView: (v: View) => void }) {
  const opts: [View, string][] = [
    ['simple', 'Simple'],
    ['advanced', 'Advanced'],
  ];
  return (
    <div
      class="inline-flex rounded-lg border border-gray-200 bg-gray-100 p-0.5 dark:border-neutral-800 dark:bg-neutral-950"
      role="group"
      aria-label="View"
    >
      {opts.map(([v, name]) => (
        <button
          aria-pressed={view === v}
          onClick={() => onView(v)}
          class={`rounded-md px-3 py-0.5 text-[12.5px] transition-colors ${view === v ? 'bg-white font-semibold text-gray-900 shadow-sm dark:bg-neutral-800 dark:text-neutral-100' : 'text-gray-500 hover:text-gray-800 dark:text-neutral-400 dark:hover:text-neutral-200'}`}
        >
          {name}
        </button>
      ))}
    </div>
  );
}

export function BarButton({
  onClick,
  disabled,
  children,
}: {
  onClick: () => void;
  disabled?: boolean;
  children: ComponentChildren;
}) {
  return (
    <button
      class="inline-flex h-7 items-center gap-1.5 rounded-md border border-gray-200 bg-white px-3 text-[13px] whitespace-nowrap text-gray-800 transition-colors hover:bg-gray-50 disabled:opacity-60 dark:border-neutral-700 dark:bg-neutral-900 dark:text-neutral-100 dark:hover:bg-neutral-800"
      disabled={disabled}
      onClick={onClick}
    >
      {children}
    </button>
  );
}

/** Minimize, maximize/restore and close, drawn like Windows' own: 46 px wide, close turns red on hover. */
function WindowButtons() {
  const [max, setMax] = useState(false);
  useEffect(() => {
    if (!inTauri) return;
    const w = getCurrentWindow();
    const sync = () => w.isMaximized().then(setMax);
    sync();
    const off = w.onResized(sync);
    return () => void off.then((f) => f());
  }, []);
  const w = inTauri ? getCurrentWindow() : null;
  const btn =
    'grid w-[46px] place-items-center text-gray-800 transition-colors hover:bg-gray-900/[0.06] dark:text-neutral-200 dark:hover:bg-white/[0.08]';
  return (
    <div class="flex">
      <button class={btn} aria-label="Minimize" title="Minimize" onClick={() => w?.minimize()}>
        <svg viewBox="0 0 10 10" class="size-2.5" fill="none" stroke="currentColor" stroke-width="1">
          <path d="M0 5.5h10" />
        </svg>
      </button>
      <button
        class={btn}
        aria-label={max ? 'Restore' : 'Maximize'}
        title={max ? 'Restore' : 'Maximize'}
        onClick={() => w?.toggleMaximize()}
      >
        <svg viewBox="0 0 10 10" class="size-2.5" fill="none" stroke="currentColor" stroke-width="1">
          {max ? <path d="M2.5 2.5V.5h7v7h-2M.5 2.5h7v7h-7z" /> : <rect x=".5" y=".5" width="9" height="9" />}
        </svg>
      </button>
      <button
        class="grid w-[46px] place-items-center text-gray-800 transition-colors hover:bg-[#c42b1c] hover:text-white dark:text-neutral-200"
        aria-label="Close"
        title="Close"
        onClick={() => w?.close()}
      >
        <svg viewBox="0 0 10 10" class="size-2.5" fill="none" stroke="currentColor" stroke-width="1">
          <path d="M.5.5l9 9M9.5.5l-9 9" />
        </svg>
      </button>
    </div>
  );
}
