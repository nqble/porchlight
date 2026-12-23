// The Simple view (the default): one headline that says whether anything is wrong, only the things that need a
// decision (each with its two answers), who is home right now, and three plain checks. Everything else lives in
// the Advanced view (sections/advanced.tsx).
import { useState } from 'preact/hooks';
import { useDismiss, useMarkKnown } from '../data/api';
import { Help } from '../components/help';
import { Icon } from '../components/icons';
import { Logo } from '../components/logo';
import { card } from '../components/ui';
import {
  DAY,
  ago,
  fmtDay,
  fmtTime,
  kind,
  label,
  shortVendor,
  type Alert,
  type Dashboard,
  type Device,
  type Presence,
} from '../data/lib';
import { alertOpen, needsLook, netName, newDevices, openAlerts, thingsText } from '../data/status';
import type { Page } from './advanced';

/** A device on for longer than this reads "Always on" instead of "Since 8:02 AM". */
const ALWAYS_ON_AFTER = 20 * 60 * 60_000;

/** The Advanced page that explains an alert, when it is not about one device. */
const PAGE_FOR: Record<string, Page> = {
  'router-changed': 'router',
  'router-spoof': 'router',
  'port-opened': 'router',
  'dhcp-rogue': 'router',
  'router-dns-changed': 'router',
  'rogue-wifi': 'wifi',
  'dns-changed': 'internet',
  'dns-leak': 'internet',
  'hosts-changed': 'internet',
  'isp-changed': 'internet',
};

export function SimpleView({
  data,
  p,
  onOpen,
  onAdvanced,
}: {
  data: Dashboard;
  p: Presence;
  onOpen: (mac: string) => void;
  onAdvanced: (page: Page) => void;
}) {
  const n = needsLook(data);
  const net = netName(data);
  const t = data.status.generated;
  const err = data.status.scanError;
  return (
    <div class="appear mx-auto max-w-[760px] px-7 pt-9 pb-10">
      <div class="mb-7 flex items-center gap-5">
        <div class="grid size-[76px] shrink-0 place-items-center rounded-[22px] border border-gray-200 bg-[radial-gradient(circle_at_50%_70%,rgb(251_191_36/0.2),transparent_70%)] bg-white dark:border-neutral-800 dark:bg-[radial-gradient(circle_at_50%_70%,rgb(251_191_36/0.1),transparent_70%)] dark:bg-neutral-900">
          <Logo class="size-10" />
        </div>
        <div>
          <h1 class="font-display text-[28px] leading-tight font-semibold tracking-tight">
            {n ? thingsText(n) : err ? `Couldn't check ${net}` : `All quiet on ${net}`}
          </h1>
          <p class="mt-1 text-gray-500 dark:text-neutral-400">
            {n && !err ? (
              `Everything else on ${net} looks normal.`
            ) : (
              <>
                {!err && <span class="text-good">● </span>}
                {t ? `${err ? 'Last tried' : 'Last check'} ${ago(t)}` : 'Waiting for the first scan'}
              </>
            )}
          </p>
        </div>
      </div>

      {(n > 0 || err) && (
        <div class="mb-7 grid gap-2.5">
          {err && (
            <Item
              tone="bad"
              icon="warn"
              help="scan-failed"
              title="The last scan didn't work"
              text={`${err} The next scan tries again.`}
            />
          )}
          {openAlerts(data).map((a) => (
            <AlertItem key={a.id} a={a} onOpen={onOpen} onAdvanced={onAdvanced} />
          ))}
          {newDevices(data).map((d) => (
            <NewDevice key={d.mac} d={d} />
          ))}
        </div>
      )}

      <Home data={data} p={p} onOpen={onOpen} />
      <Checks data={data} net={net} />

      <p class="mt-6 text-center text-[13px] text-gray-500 dark:text-neutral-400">
        Curious about the details?{' '}
        <button
          class="font-semibold text-brand-700 hover:underline dark:text-brand-300"
          onClick={() => onAdvanced('overview')}
        >
          Switch to Advanced
        </button>
      </p>
    </div>
  );
}

// ---------- things that need a decision ----------
function Item({
  tone,
  icon,
  help,
  title,
  text,
  children,
}: {
  tone: 'bad' | 'warn';
  icon: string;
  /** The page behind the "?" (components/help.tsx). */
  help: string;
  title: string;
  text: string;
  children?: preact.ComponentChildren;
}) {
  return (
    <div class={`${card} flex items-start gap-3.5 px-[18px] py-4`}>
      <div
        class={`grid size-[34px] shrink-0 place-items-center rounded-[9px] ${tone === 'bad' ? 'bg-rose-50 text-rose-600 dark:bg-rose-500/10 dark:text-rose-400' : 'bg-amber-50 text-amber-600 dark:bg-amber-500/10 dark:text-amber-400'}`}
      >
        <Icon name={icon} class="size-4" />
      </div>
      <div class="min-w-0 flex-1">
        <div class="flex items-center gap-2 font-semibold">
          {title}
          <Help topic={help} about={title} />
        </div>
        <div class="selectable mt-px text-[13px] text-gray-500 dark:text-neutral-400">{text}</div>
      </div>
      {children && <div class="flex shrink-0 gap-1.5 self-center">{children}</div>}
    </div>
  );
}

const primary =
  'rounded-md bg-brand-600 px-3 py-1.5 text-[13px] font-semibold text-white transition-colors hover:bg-brand-700 dark:bg-brand-400 dark:text-neutral-950 dark:hover:bg-brand-300';
const secondary =
  'rounded-md border border-gray-200 bg-white px-3 py-1.5 text-[13px] text-gray-800 transition-colors hover:bg-gray-50 dark:border-neutral-700 dark:bg-neutral-900 dark:text-neutral-100 dark:hover:bg-neutral-800';
const ghost =
  'rounded-md px-3 py-1.5 text-[13px] text-gray-500 transition-colors hover:bg-gray-100 hover:text-gray-800 dark:text-neutral-400 dark:hover:bg-neutral-800 dark:hover:text-neutral-100';

function AlertItem({
  a,
  onOpen,
  onAdvanced,
}: {
  a: Alert;
  onOpen: (mac: string) => void;
  onAdvanced: (page: Page) => void;
}) {
  const dismiss = useDismiss();
  const more = () => (a.mac ? onOpen(a.mac) : onAdvanced(PAGE_FOR[a.kind] ?? 'alerts'));
  return (
    <Item tone="bad" icon="warn" help={a.kind} title={a.title} text={a.body}>
      <button class={primary} onClick={more}>
        What to do
      </button>
      <button class={ghost} disabled={dismiss.isPending} onClick={() => dismiss.mutate(a.id)}>
        Got it
      </button>
    </Item>
  );
}

function NewDevice({ d }: { d: Device }) {
  const known = useMarkKnown();
  const [unknown, setUnknown] = useState(false);
  const k = kind(d)[0];
  const what = k === 'phone' || k === 'tablet' || k === 'computer' ? k : 'device';
  const maker = d.vendor ? `${shortVendor(d.vendor)} · ` : '';
  const when = `${fmtDay(d.firstSeen ?? 0)}, ${fmtTime(d.firstSeen ?? 0)}`;
  return (
    <Item
      tone="warn"
      icon={k}
      help="new-device"
      title={`A new ${what} joined: ${label(d)}`}
      text={
        unknown
          ? "Change your Wi-Fi password so it can't rejoin, then reconnect your own devices."
          : `${maker}${when}. Is it someone in your home?`
      }
    >
      <button class={secondary} disabled={known.isPending} onClick={() => known.mutate(d.mac)}>
        It's ours
      </button>
      {!unknown && (
        <button class={ghost} onClick={() => setUnknown(true)}>
          I don't know it
        </button>
      )}
    </Item>
  );
}

// ---------- home right now ----------
function Home({ data, p, onOpen }: { data: Dashboard; p: Presence; onOpen: (mac: string) => void }) {
  const now = data.status.generated ?? Date.now();
  const people = data.devices.filter((d) => d.mac !== 'THIS-PC' && kind(d)[0] !== 'router');
  const on = people.filter((d) => p.onlineNow(d.mac)).sort((a, b) => label(a).localeCompare(label(b)));
  const left = people
    .filter((d) => !p.onlineNow(d.mac) && (d.lastSeen ?? 0) > now - DAY)
    .sort((a, b) => (b.lastSeen ?? 0) - (a.lastSeen ?? 0));
  const status = (d: Device) => {
    if (!p.onlineNow(d.mac)) return `Left ${fmtTime(d.lastSeen ?? 0)}`;
    const since = p.onlineSince(d.mac);
    if (since && now - since.t >= ALWAYS_ON_AFTER) return 'Always on';
    return since?.joined ? `Since ${fmtTime(since.t)}` : 'Online';
  };
  return (
    <section class={`${card} mb-[18px] p-[18px]`}>
      <div class="mb-3.5 flex items-baseline justify-between">
        <h2 class="text-[15px] font-semibold">Home right now</h2>
        <span class="num text-sm text-gray-500 dark:text-neutral-400">
          {on.length} of {people.length} devices
        </span>
      </div>
      {on.length + left.length ? (
        <div class="grid grid-cols-[repeat(auto-fill,minmax(150px,1fr))] gap-2">
          {[...on, ...left].map((d) => {
            const away = !p.onlineNow(d.mac);
            return (
              <button
                key={d.mac}
                onClick={() => onOpen(d.mac)}
                class={`flex min-w-0 items-center gap-2.5 rounded-lg px-2.5 py-2 text-left transition-colors ${away ? 'border border-dashed border-gray-200 hover:bg-gray-50 dark:border-neutral-800 dark:hover:bg-neutral-800/40' : 'bg-gray-100/70 hover:bg-gray-100 dark:bg-neutral-800/50 dark:hover:bg-neutral-800'}`}
              >
                <span
                  class={`grid size-[30px] shrink-0 place-items-center rounded-lg border bg-white dark:bg-neutral-900 ${d.isNew ? 'border-amber-300 text-amber-600 dark:border-amber-500/40 dark:text-amber-400' : 'border-gray-200 text-gray-500 dark:border-neutral-700 dark:text-neutral-400'}`}
                >
                  <Icon name={kind(d)[0]} class="size-4" />
                </span>
                <span class="min-w-0">
                  <span
                    class={`block truncate text-[13px] ${away ? 'font-medium text-gray-500 dark:text-neutral-400' : 'font-semibold'}`}
                  >
                    {label(d)}
                  </span>
                  <span class="num block text-[11.5px] text-gray-500 dark:text-neutral-400">{status(d)}</span>
                </span>
              </button>
            );
          })}
        </div>
      ) : (
        <p class="py-6 text-center text-sm text-gray-500 dark:text-neutral-400">
          Devices show up here after the first scan.
        </p>
      )}
    </section>
  );
}

// ---------- three plain checks ----------
type Check = { tone: 'ok' | 'bad' | 'none'; title: string; text: string };

function Checks({ data, net }: { data: Dashboard; net: string }) {
  const h = data.health;
  const down = h.outages.find((o) => o.ongoing);
  const outages = h.outages.length;
  const w = data.wifi;
  const checks: Check[] = [
    down
      ? { tone: 'bad', title: 'Internet is down', text: `Since ${fmtTime(down.start)}` }
      : h.internetUptime == null
        ? { tone: 'none', title: 'Internet not checked yet', text: 'Checked every minute' }
        : {
            tone: 'ok',
            title: 'Internet working',
            text: outages ? `${outages} short outage${outages > 1 ? 's' : ''} this week` : 'No outages this week',
          },
    alertOpen(data, ['router-spoof', 'router-changed'])
      ? { tone: 'bad', title: 'Router may be impersonated', text: 'See the alert above' }
      : { tone: 'ok', title: 'Router is genuine', text: 'Nothing is pretending to be it' },
    alertOpen(data, ['rogue-wifi'])
      ? { tone: 'bad', title: 'A copy of your Wi-Fi is nearby', text: 'See the alert above' }
      : w.state === 'ok'
        ? { tone: 'ok', title: 'No fake Wi-Fi nearby', text: `Only your ${net}` }
        : {
            tone: 'none',
            title: 'Fake Wi-Fi not checked',
            text:
              w.state === 'off' ? 'Wi-Fi is off on this PC' : w.state === 'disabled' ? 'Off in Settings' : 'Not yet',
          },
  ];
  return (
    <div class="grid grid-cols-3 gap-2.5">
      {checks.map((c) => (
        <div class={`${card} flex items-start gap-2.5 px-4 py-3.5`}>
          <Icon
            name={c.tone === 'bad' ? 'warn' : c.tone === 'ok' ? 'ok' : 'unknown'}
            class={`mt-0.5 size-[15px] shrink-0 ${c.tone === 'bad' ? 'text-rose-600 dark:text-rose-400' : c.tone === 'ok' ? 'text-good' : 'text-gray-400 dark:text-neutral-500'}`}
          />
          <div class="min-w-0">
            <div class="text-[13.5px] font-semibold">{c.title}</div>
            <div class="text-[12.5px] text-gray-500 dark:text-neutral-400">{c.text}</div>
          </div>
        </div>
      ))}
    </div>
  );
}
