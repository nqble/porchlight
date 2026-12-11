// The dashboard window: the header, the four tabs (Overview, Devices, Internet, Wi-Fi), alert banners and the
// footer. Each tab's content lives in sections/; shared pieces in components/; data and formatting in data/.
import { useEffect, useMemo, useState } from 'preact/hooks';
import type { ComponentChildren } from 'preact';
import { useDashboard, useDismiss, useMarkKnown, useScanNow } from './data/api';
import { PrivacyCard, RouterCard, SpeedCard } from './sections/internet';
import { SettingsPanel } from './sections/settings';
import { DeviceDetails } from './sections/details';
import { History, OutageList, ResponseChart } from './sections/health';
import { NearbyList, SafetyChecks, WifiSignal } from './sections/wifi';
import { Heatmap, Timeline } from './components/charts';
import { Icon } from './components/icons';
import { getCurrentWindow } from '@tauri-apps/api/window';
import {
  DAY,
  ago,
  fmtDate,
  fmtDay,
  fmtHour,
  fmtTime,
  kind,
  label,
  presence,
  SECURITY,
  type Alert,
  type Dashboard,
  type Device,
  type Presence,
} from './data/lib';
import { TipProvider } from './components/tip';
import { Logo } from './components/logo';
import { card, inTauri, Dot, Count, Banner, Kpi, SectionHead } from './components/ui';
import { OldDevices, Legend, Devices, Feed } from './sections/devices';

export function App() {
  const q = useDashboard();
  // re-render every minute so "5 min ago" stays true
  const [, tick] = useState(0);
  useEffect(() => {
    const t = setInterval(() => tick((n) => n + 1), 60_000);
    return () => clearInterval(t);
  }, []);

  if (q.isPending)
    return (
      <Shell>
        <div class="py-32 text-center text-sm text-gray-500">Loading…</div>
      </Shell>
    );
  if (q.isError)
    return (
      <Shell>
        <div class="py-32 text-center text-sm text-rose-600">Could not read the data: {String(q.error)}</div>
      </Shell>
    );
  return (
    <TipProvider>
      <Dash data={q.data} />
    </TipProvider>
  );
}

function Shell({ children }: { children: ComponentChildren }) {
  return <div class="mx-auto max-w-7xl px-8 py-8">{children}</div>;
}

type Tab = 'overview' | 'devices' | 'internet' | 'wifi';

function Dash({ data }: { data: Dashboard }) {
  const p = useMemo(() => presence(data), [data]);
  // The window starts hidden (no white flash) with the theme's background. Show it as soon as the dashboard
  // has rendered. (Not requestAnimationFrame: a hidden window hardly runs frames, which delayed this ~1.7 s.)
  useEffect(() => {
    if (!inTauri) return;
    const w = getCurrentWindow();
    setTimeout(() => w.show().then(() => w.setFocus()), 0);
  }, []);
  const now = data.status.generated ?? Date.now();
  const devices = data.devices;
  const online = devices.filter((d) => p.onlineNow(d.mac));
  const fresh = devices.filter((d) => d.isNew);
  const weekAgo = Date.now() - 7 * DAY;
  const thisWeek = devices.filter((d) => (d.lastSeen ?? 0) >= weekAgo);
  const busiest = useMemo(() => busiestHour(p), [p]);
  const [openMac, setOpenMac] = useState<string | null>(null);
  const [settings, setSettings] = useState(new URLSearchParams(location.search).has('settings'));
  const [tab, setTabState] = useState<Tab>(() => {
    const t = new URLSearchParams(location.search).get('tab') ?? localStorage.getItem('tab');
    return (['overview', 'devices', 'internet', 'wifi'] as const).find((x) => x === t) ?? 'overview';
  });
  const setTab = (t: Tab) => {
    setTabState(t);
    localStorage.setItem('tab', t);
    scrollTo({ top: 0 });
  };
  const opened = openMac ? devices.find((d) => d.mac === openMac) : undefined;
  const h = data.health;
  const alerts = data.alerts.filter((a) => SECURITY.has(a.kind) && !a.dismissed && a.t > Date.now() - 7 * DAY);
  const routerRisky = devices.find((d) => d.ip === data.status.router)?.ports?.some((o) => o.risky);
  const tabs: [Tab, string, string, ComponentChildren?][] = [
    [
      'overview',
      'Overview',
      'home',
      alerts.length ? (
        <Dot tone="bad" n={alerts.length} label={alerts.length === 1 ? 'security alert' : 'security alerts'} />
      ) : null,
    ],
    [
      'devices',
      'Devices',
      'phone',
      fresh.length ? (
        <Dot tone="warn" n={fresh.length} label={fresh.length === 1 ? 'new device' : 'new devices'} />
      ) : (
        <Count n={online.length} />
      ),
    ],
    [
      'internet',
      'Internet',
      'globe',
      h.outages.some((o) => o.ongoing) || data.online.dnsMullvad === false || routerRisky ? (
        <Dot tone="bad" label="needs a look" />
      ) : null,
    ],
    ['wifi', 'Wi-Fi', 'wifi', null],
  ];

  return (
    <Shell>
      <Header data={data} onSettings={() => setSettings(true)} />
      <nav
        class="sticky top-0 z-30 mb-6 border-b border-gray-200 bg-gray-50 dark:border-neutral-800 dark:bg-neutral-950"
        role="tablist"
        aria-label="Sections"
      >
        <div class="flex gap-1">
          {tabs.map(([t, name, icon, badge]) => (
            <button
              role="tab"
              aria-selected={tab === t}
              onClick={() => setTab(t)}
              class={`relative -mb-px inline-flex items-center gap-2 border-b-2 px-3 py-3 text-sm transition-colors ${tab === t ? 'border-brand-600 font-semibold text-gray-900 dark:border-brand-400 dark:text-neutral-100' : 'border-transparent text-gray-500 hover:text-gray-800 dark:text-neutral-400 dark:hover:text-neutral-200'}`}
            >
              <Icon name={icon} class="size-4" />
              {name}
              {badge}
            </button>
          ))}
        </div>
      </nav>

      {tab === 'overview' && (
        <div class="appear">
          {alerts.map((a) => (
            <AlertBanner a={a} devices={devices} onOpen={setOpenMac} />
          ))}
          <Verdict data={data} fresh={fresh} onOpen={setOpenMac} />
          <div class="mb-6 grid grid-cols-4 gap-4 max-[900px]:grid-cols-2">
            <Kpi
              label="On your Wi-Fi now"
              value={online.length}
              hint={`Out of ${devices.length} seen so far`}
              onClick={() => setTab('devices')}
            />
            <Kpi
              label="New this week"
              value={fresh.length}
              hint={fresh.length ? 'Check you know them' : 'Nothing new joined'}
              tone={fresh.length ? 'warn' : undefined}
              onClick={() => setTab('devices')}
            />
            <Kpi
              label="Internet this week"
              value={h.internetUptime != null ? `${h.internetUptime}%` : '—'}
              hint={
                h.internetUptime == null
                  ? 'Checking every minute'
                  : `${h.outages.length ? `${h.outages.length} outage${h.outages.length > 1 ? 's' : ''}` : 'No outages'}${h.internetTypicalMs != null ? ` · ${Math.round(h.internetTypicalMs)} ms typical` : ''}`
              }
              tone={h.outages.some((o) => o.ongoing) ? 'bad' : undefined}
              onClick={() => setTab('internet')}
            />
            <Kpi
              label="Usually busiest"
              value={busiest ? fmtHour(busiest.hour) : '—'}
              hint={busiest ? `About ${busiest.avg} devices online` : 'Needs a few days of scans'}
            />
          </div>
          <SectionHead title="Safety checks" note="All run on their own; you only need to act on red" />
          <SafetyChecks data={data} onGo={setTab} />
          <SectionHead title="Recent activity" note="When devices connect to and disconnect from your network" />
          <Feed data={data} p={p} onOpen={setOpenMac} />
        </div>
      )}

      {tab === 'devices' && (
        <div class="appear">
          <section class="mb-8">
            <Devices devices={devices} online={online} fresh={fresh} p={p} now={now} onOpen={setOpenMac} />
          </section>
          <OldDevices devices={devices} onOpen={setOpenMac} />
          <section class="mb-8">
            <SectionHead title="Last 24 hours" note={<Legend />} />
            <div class={`${card} p-5`}>
              <Timeline devices={devices} p={p} now={now} />
            </div>
          </section>
          <section class="mb-10">
            <SectionHead title="Busy times this week" note="Most devices online in each hour" />
            <div class={`${card} p-5`}>
              <Heatmap p={p} now={now} />
            </div>
          </section>
        </div>
      )}

      {tab === 'internet' && (
        <div class="appear">
          <section class="mb-8">
            <SectionHead
              title="Connection"
              note={h.lastCheck ? `Checked every minute · last ${fmtTime(h.lastCheck)}` : 'Checked every minute'}
            />
            <div class="grid grid-cols-[minmax(0,1fr)_340px] gap-6 max-[1100px]:grid-cols-1">
              <div class={`${card} p-5`}>
                <ResponseChart h={h} now={Date.now()} />
              </div>
              <div class={`${card} self-start overflow-hidden`}>
                <div class="border-b border-gray-100 px-5 py-3 text-sm font-semibold dark:border-neutral-800">
                  Outages this week
                </div>
                <OutageList h={h} />
              </div>
            </div>
          </section>
          <section class="mb-8">
            <SectionHead title="Privacy, speed and router" />
            <div class="grid grid-cols-2 items-start gap-6 max-[1000px]:grid-cols-1">
              <div class="flex flex-col gap-6">
                <PrivacyCard data={data} />
                <RouterCard data={data} />
              </div>
              <SpeedCard data={data} />
            </div>
          </section>
          <section class="mb-10">
            <SectionHead
              title="History"
              note={`${thisWeek.length} different devices this week · ${devices.length} since ${fmtDate(Math.min(...devices.map((d) => d.firstSeen ?? now)))}`}
            />
            <div class={`${card} p-5`}>
              <History daily={data.daily} />
            </div>
          </section>
        </div>
      )}

      {tab === 'wifi' && (
        <div class="appear">
          <section class="mb-8">
            <SectionHead
              title="Your Wi-Fi at this PC"
              note={data.wifi.checked ? `Listened ${fmtTime(data.wifi.checked)}` : 'Listens with each scan'}
            />
            <div class="grid grid-cols-[minmax(0,1fr)_340px] gap-6 max-[1100px]:grid-cols-1">
              <div class={`${card} p-5`}>
                <WifiSignal w={data.wifi} scanMinutes={data.settings.scanMinutes || 15} />
              </div>
              <div class={`${card} self-start overflow-hidden`}>
                <div class="border-b border-gray-100 px-5 py-3 text-sm font-semibold dark:border-neutral-800">
                  Networks nearby{' '}
                  {data.wifi.nearby.length ? (
                    <span class="num font-normal text-gray-500 dark:text-neutral-400">
                      {new Set(data.wifi.nearby.map((n) => n.ssid)).size}
                    </span>
                  ) : null}
                </div>
                <NearbyList w={data.wifi} />
              </div>
            </div>
          </section>
        </div>
      )}

      <Footer data={data} scans={p.scans.length} />
      {opened && <DeviceDetails d={opened} p={p} now={now} onClose={() => setOpenMac(null)} />}
      {settings && <SettingsPanel data={data} onClose={() => setSettings(false)} />}
    </Shell>
  );
}

/** Devices not seen for a month: probably gone for good (an old phone, a visitor). */

// ---------- header ----------
function Header({ data, onSettings }: { data: Dashboard; onSettings: () => void }) {
  const scan = useScanNow();
  const busy = data.scanning || scan.isPending;
  const t = data.status.generated;
  return (
    <header class="mb-4 flex items-end justify-between gap-4">
      <div class="flex items-center gap-3">
        <Logo class="size-10 shrink-0 drop-shadow-sm" />
        <div>
          <h1 class="font-display text-[28px] leading-tight font-semibold tracking-tight">Porchlight</h1>
          <p class="mt-0.5 flex flex-wrap items-center gap-x-2 text-sm text-gray-500 dark:text-neutral-400">
            {/* the home network: its Wi-Fi name (Settings), or the router when none is chosen yet */}
            <span
              class="selectable inline-flex items-center gap-1 font-medium text-gray-700 dark:text-neutral-200"
              title={`Router ${data.status.router}`}
            >
              <Icon name="home" class="size-3.5 text-gray-500 dark:text-neutral-400" />
              {data.wifi.homeSsid ?? `Network at ${data.status.router || 'your router'}`}
            </span>
            <span aria-hidden="true" class="text-gray-300 dark:text-neutral-600">
              ·
            </span>
            <span>
              {busy ? (
                'Scanning your network…'
              ) : t ? (
                <>
                  Last scan {fmtTime(t)} · {ago(t)}
                </>
              ) : (
                'No scan yet'
              )}
            </span>
          </p>
        </div>
      </div>
      <div class="flex items-center gap-2">
        {data.update && (
          <button
            class="inline-flex h-9 items-center gap-1.5 rounded-lg border border-brand-200 bg-brand-50 px-3 text-sm font-medium text-brand-700 transition-colors hover:bg-brand-100 dark:border-brand-800 dark:bg-brand-950 dark:text-brand-300 dark:hover:bg-brand-900"
            title={`Porchlight ${data.update.version} is ready to install`}
            onClick={onSettings}
          >
            <Icon name="download" class="size-4" />
            Update available
          </button>
        )}
        <button
          class="grid size-9 place-items-center rounded-lg border border-gray-200 bg-white text-gray-500 transition-colors hover:bg-gray-50 hover:text-gray-800 dark:border-neutral-700 dark:bg-neutral-900 dark:text-neutral-400 dark:hover:bg-neutral-800 dark:hover:text-neutral-100"
          aria-label="Settings"
          title="Settings"
          onClick={onSettings}
        >
          <Icon name="gear" class="size-[18px]" />
        </button>
        <button
          class="inline-flex h-9 items-center gap-2 rounded-lg bg-brand-600 px-4 text-sm font-medium text-white shadow-sm shadow-brand-600/20 transition-colors hover:bg-brand-700 disabled:opacity-70 dark:bg-brand-500 dark:hover:bg-brand-600"
          disabled={busy}
          onClick={() => scan.mutate()}
        >
          <Icon name="refresh" class={`size-4 ${busy ? 'spin' : ''}`} />
          {busy ? 'Scanning' : 'Scan now'}
        </button>
      </div>
    </header>
  );
}

// ---------- alerts ----------
function AlertBanner({ a, devices, onOpen }: { a: Alert; devices: Device[]; onOpen: (mac: string) => void }) {
  const dismiss = useDismiss();
  const dev = a.mac ? devices.find((d) => d.mac === a.mac) : undefined;
  return (
    <Banner tone="bad" icon="shield" title={a.title}>
      <span class="selectable">{a.body}</span>
      <span class="mt-3 flex flex-wrap items-center gap-2">
        {dev && (
          <button
            class="rounded-md bg-gray-900 px-2.5 py-1 text-xs font-medium text-white hover:bg-gray-700 dark:bg-neutral-100 dark:text-neutral-900 dark:hover:bg-white"
            onClick={() => onOpen(dev.mac)}
          >
            See {label(dev)}
          </button>
        )}
        <button
          class={
            dev
              ? 'rounded-md bg-white px-2.5 py-1 text-xs font-medium text-gray-800 ring-1 ring-rose-200 hover:bg-rose-50 dark:bg-neutral-900 dark:text-neutral-100 dark:ring-rose-900/60 dark:hover:bg-neutral-800'
              : 'rounded-md bg-gray-900 px-2.5 py-1 text-xs font-medium text-white hover:bg-gray-700 dark:bg-neutral-100 dark:text-neutral-900 dark:hover:bg-white'
          }
          onClick={() => dismiss.mutate(a.id)}
        >
          Got it
        </button>
        <span class="text-xs text-gray-500 dark:text-neutral-400">
          {fmtDay(a.t)}, {fmtTime(a.t)}
        </span>
      </span>
    </Banner>
  );
}

// ---------- verdict ----------
function Verdict({ data, fresh, onOpen }: { data: Dashboard; fresh: Device[]; onOpen: (mac: string) => void }) {
  const known = useMarkKnown();
  const err = data.status.scanError;
  if (err)
    return (
      <Banner tone="bad" icon="warn" title="The last scan didn't work">
        {err} The next scan tries again automatically.
      </Banner>
    );
  if (!fresh.length)
    return (
      <Banner tone="good" icon="ok" title="No unknown devices on your Wi-Fi">
        Every device has been here before. You'll get a notification if a new one joins.
      </Banner>
    );
  return (
    <Banner tone="warn" icon="warn" title={`${fresh.length} new device${fresh.length > 1 ? 's' : ''} joined this week`}>
      <span>Check that you know {fresh.length > 1 ? 'them' : 'it'}. If not, change your Wi-Fi password.</span>
      <ul class="mt-3 flex flex-wrap gap-2">
        {fresh.map((d) => (
          <li class="inline-flex items-center gap-2 rounded-lg bg-white/70 py-1 pr-1 pl-3 text-sm text-gray-800 ring-1 ring-amber-200 dark:bg-neutral-900/60 dark:text-neutral-100 dark:ring-amber-900/60">
            <Icon name={kind(d)[0]} class="size-4 text-gray-500 dark:text-neutral-400" />
            <button class="font-medium hover:underline" onClick={() => onOpen(d.mac)}>
              {label(d)}
            </button>
            <span class="text-xs text-gray-500 dark:text-neutral-400">
              {fmtDay(d.firstSeen ?? 0)}, {fmtTime(d.firstSeen ?? 0)}
            </span>
            <button
              class="rounded-md bg-gray-900 px-2.5 py-1 text-xs font-medium text-white transition-colors hover:bg-gray-700 dark:bg-neutral-100 dark:text-neutral-900 dark:hover:bg-white"
              onClick={() => known.mutate(d.mac)}
            >
              That's mine
            </button>
          </li>
        ))}
      </ul>
    </Banner>
  );
}

// ---------- footer ----------
function Footer({ data, scans }: { data: Dashboard; scans: number }) {
  return (
    <footer class="flex items-center justify-between gap-4 border-t border-gray-200 pt-4 pb-2 text-xs text-gray-500 dark:border-neutral-800 dark:text-neutral-400">
      <span>
        Scans every {data.settings.scanMinutes === 60 ? 'hour' : `${data.settings.scanMinutes} minutes`} and checks the
        internet every minute. Everything stays on this PC.
      </span>
      <span class="num">
        Router {data.status.router || '—'} · {scans} scans this week
      </span>
    </footer>
  );
}

function busiestHour(p: Presence) {
  const sum = Array(24).fill(0),
    n = Array(24).fill(0);
  p.scans.forEach((s, i) => {
    const h = new Date(s.t).getHours();
    sum[h] += p.counts[i];
    n[h]++;
  });
  const days = new Set(p.scans.map((s) => new Date(s.t).toDateString())).size;
  if (days < 2) return null;
  let best = -1,
    avg = 0;
  for (let h = 0; h < 24; h++)
    if (n[h] && sum[h] / n[h] > avg) {
      avg = sum[h] / n[h];
      best = h;
    }
  return best < 0 ? null : { hour: best, avg: Math.round(avg) };
}
