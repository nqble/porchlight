// The Wi-Fi as heard from this PC (its radio only listens), and the safety checks strip.
import { useLayoutEffect, useRef, useState } from 'preact/hooks';
import { useHomeWifi } from '../data/api';
import { Help } from '../components/help';
import { Icon } from '../components/icons';
import { DAY, fmtDay, fmtTime, signalWord, type Alert, type Dashboard, type Nearby, type Wifi } from '../data/lib';
import { lastWeek } from '../data/days';
import { useTip } from '../components/tip';
import { dnsAnswer } from '../data/status';
import type { Page } from './advanced';

// ---------- safety checks ----------
type Check = {
  name: string;
  ok: boolean;
  text: string;
  icon: string;
  /** The page behind the "?" shown while the check warns (components/help.tsx). */
  help: string;
};

/** Eight quiet checks: green tick or red warning, always with words. Each opens the page with its details. */
export function SafetyChecks({
  data,
  onGo,
  narrow,
}: {
  data: Dashboard;
  onGo: (page: Page) => void;
  /** Two columns, for a panel beside the connection chart. */
  narrow?: boolean;
}) {
  const open = (kinds: string[]) =>
    data.alerts.some((a: Alert) => kinds.includes(a.kind) && !a.dismissed && a.t > Date.now() - 7 * DAY);
  const w = data.wifi,
    o = data.online;
  const dns = dnsAnswer(data);
  const checks: (Check & { tab: Page })[] = [
    {
      name: 'Router',
      icon: 'router',
      tab: 'router',
      help: open(['router-spoof']) ? 'router-spoof' : 'router-changed',
      ok: !open(['router-spoof', 'router-changed']),
      text: open(['router-spoof', 'router-changed'])
        ? 'Something may be impersonating it'
        : 'Nothing is pretending to be it',
    },
    {
      name: 'Port openings',
      icon: 'router',
      tab: 'router',
      help: 'port-opened',
      ok: !open(['port-opened']),
      text: open(['port-opened'])
        ? 'A device opened a new one'
        : data.upnp.state === 'ok'
          ? data.upnp.maps.length
            ? `${data.upnp.maps.length} open, all seen before`
            : 'None open'
          : data.upnp.state === 'off'
            ? "Router didn't answer (UPnP looks off)"
            : data.upnp.state === 'error'
              ? "Not checked: couldn't ask the router"
              : 'Not checked yet',
    },
    {
      name: 'Address handout',
      icon: 'router',
      tab: 'router',
      help: !open(['dhcp-rogue']) && open(['router-dns-changed']) ? 'router-dns-changed' : 'dhcp-rogue',
      ok: !open(['dhcp-rogue', 'router-dns-changed']) && data.dhcp.state !== 'rogue',
      text: open(['dhcp-rogue'])
        ? 'Another device hands them out'
        : open(['router-dns-changed'])
          ? "Router's DNS changed"
          : data.dhcp.state === 'rogue'
            ? 'Another device hands them out'
            : data.dhcp.state === 'ok'
              ? data.dhcp.servers.some((ip) => ip !== data.status.router)
                ? 'Your router and devices marked as yours'
                : 'Only your router'
              : data.dhcp.state === 'unavailable'
                ? 'Not checked: no answer reached this PC'
                : data.dhcp.state === 'error'
                  ? "Not checked: couldn't send the request"
                  : 'Not checked yet',
    },
    {
      name: 'Fake Wi-Fi',
      icon: 'wifi',
      tab: 'wifi',
      help: 'rogue-wifi',
      ok: !open(['rogue-wifi']),
      text: open(['rogue-wifi'])
        ? 'A copy of your Wi-Fi is nearby'
        : w.state === 'ok'
          ? 'No copies of your Wi-Fi nearby'
          : w.state === 'off'
            ? 'Not checked: Wi-Fi is off on this PC'
            : w.state === 'disabled'
              ? 'Not checked: turned off in Settings'
              : 'Not checked yet',
    },
    {
      name: 'DNS lookups',
      icon: 'shield',
      tab: 'internet',
      help: 'dns-leak',
      ok: dns.state !== 'skipped',
      text:
        dns.state !== 'unchecked'
          ? dns.text.replace('Your lookups are answered', 'Answered')
          : data.settings.onlineChecks
            ? 'Not checked yet'
            : 'Not checked: turned off in Settings',
    },
    {
      name: 'DNS settings',
      icon: 'globe',
      tab: 'internet',
      help: 'dns-changed',
      ok: !open(['dns-changed']),
      text: open(['dns-changed'])
        ? 'Changed recently'
        : data.dns.length
          ? `Unchanged · ${shortDns(data.dns)}`
          : 'Not checked yet',
    },
    {
      name: 'Hosts file',
      icon: 'doc',
      tab: 'internet',
      help: 'hosts-changed',
      ok: !open(['hosts-changed']),
      text: open(['hosts-changed'])
        ? 'Changed recently'
        : data.hostsEntries
          ? `Unchanged · ${data.hostsEntries} entr${data.hostsEntries === 1 ? 'y' : 'ies'}`
          : 'Empty, as normal',
    },
    {
      name: 'Internet provider',
      icon: 'globe',
      tab: 'internet',
      help: 'isp-changed',
      ok: !open(['isp-changed']),
      text: open(['isp-changed'])
        ? 'Looks different than before'
        : o.provider
          ? `Unchanged · ${o.provider.replace(/,? (LLC|Inc\.?|Enterprises)\b.*$/i, '')}`
          : 'Not checked yet',
    },
  ];
  const unchecked = (c: Check) => c.text.startsWith('Not checked');
  return (
    // 1px gaps over a grey card draw the dividers, whatever the number of columns
    <div
      class={`grid ${narrow ? 'grid-cols-2' : 'grid-cols-4 max-[1100px]:grid-cols-2'} gap-px overflow-hidden rounded-xl border border-gray-200/70 bg-gray-100 shadow-sm shadow-gray-900/[0.03] dark:border-neutral-800 dark:bg-neutral-800 dark:shadow-none`}
      aria-label="Safety checks"
    >
      {checks.map((c) => (
        <div class="relative">
          <button
            onClick={() => onGo(c.tab)}
            class={`flex size-full items-start gap-3 bg-white ${narrow ? 'px-4 py-3' : 'px-5 py-4'} text-left transition-colors hover:bg-gray-50 dark:bg-neutral-900 dark:hover:bg-neutral-800/60`}
          >
            <span
              class={`mt-0.5 grid size-7 shrink-0 place-items-center rounded-full ${!c.ok ? 'bg-rose-100 text-rose-700 dark:bg-rose-900/50 dark:text-rose-300' : unchecked(c) ? 'bg-gray-100 text-gray-500 dark:bg-neutral-800 dark:text-neutral-400' : 'bg-emerald-50 text-emerald-700 dark:bg-emerald-950 dark:text-emerald-400'}`}
            >
              <Icon name={!c.ok ? 'warn' : unchecked(c) ? c.icon : 'ok'} class="size-3.5" />
            </span>
            <span class="min-w-0">
              <span class="block text-sm font-semibold">{c.name}</span>
              <span
                class={`block text-xs ${c.ok ? 'text-gray-500 dark:text-neutral-400' : 'font-medium text-rose-700 dark:text-rose-300'}`}
              >
                {c.text}
              </span>
            </span>
          </button>
          {!c.ok && (
            <span class="absolute top-3 right-3">
              <Help topic={c.help} about={c.name} />
            </span>
          )}
        </div>
      ))}
    </div>
  );
}

const shortDns = (dns: string[]) => {
  const named = dns.map((d) => d.match(/\((.+)\)/)?.[1] ?? d);
  return [...new Set(named)].join(', ');
};

// ---------- Wi-Fi at this PC ----------
function useWidth<T extends HTMLElement>() {
  const ref = useRef<T>(null);
  const [w, setW] = useState(700);
  useLayoutEffect(() => {
    if (!ref.current) return;
    const ro = new ResizeObserver(([e]) => setW(Math.floor(e.contentRect.width)));
    ro.observe(ref.current);
    return () => ro.disconnect();
  }, []);
  return [ref, w] as const;
}

export function WifiSignal({ w, scanMinutes, gap }: { w: Wifi; scanMinutes: number; gap: number }) {
  const [ref, W] = useWidth<HTMLDivElement>();
  const tip = useTip();
  if (w.state === 'off' || w.state === 'unknown' || w.state === 'disabled')
    return (
      <div ref={ref} class="flex flex-col items-center gap-2 px-6 py-10 text-center text-sm">
        <span class="grid size-10 place-items-center rounded-full bg-gray-100 text-gray-500 dark:bg-neutral-800 dark:text-neutral-400">
          <Icon name="wifi" class="size-5" />
        </span>
        <span class="font-medium">
          {w.state === 'off'
            ? 'Wi-Fi is off on this PC'
            : w.state === 'disabled'
              ? 'Listening is turned off'
              : 'Not checked yet'}
        </span>
        <span class="max-w-md text-xs text-gray-500 dark:text-neutral-400">
          {w.state === 'off'
            ? 'Turn Wi-Fi on from the taskbar (no need to connect) to check for fake copies of your Wi-Fi.'
            : w.state === 'disabled'
              ? 'Turn on “Listen for nearby Wi-Fi” in Settings.'
              : 'The next scan listens for nearby Wi-Fi networks.'}
        </span>
      </div>
    );
  const home = w.nearby.filter((n) => n.home);
  const best = home.reduce<Nearby | null>((a, b) => (!a || b.signal > a.signal ? b : a), null);
  const pts = w.history;
  const now = Date.now(),
    t0 = now - 7 * DAY,
    LW = 40,
    RW = W - LW - 8,
    H = 120,
    top = 6;
  const x = (t: number) => LW + ((t - t0) / (7 * DAY)) * RW;
  const y = (v: number) => top + H - (v / 100) * H;
  let d = '',
    prev: number | null = null;
  for (const p of pts) {
    if (p.signal == null) {
      prev = null;
      continue;
    }
    d += `${prev === null || p.t - prev > gap ? 'M' : 'L'}${x(p.t).toFixed(1)},${y(p.signal).toFixed(1)}`;
    prev = p.t;
  }
  const sameChannel = best ? w.nearby.filter((n) => !n.home && n.channel === best.channel).length : 0;
  const days = lastWeek(now).map((day) => day.start);
  return (
    <div ref={ref}>
      {best ? (
        <div class="mb-4 flex flex-wrap items-start gap-x-10 gap-y-3">
          <div>
            <div class="text-xs text-gray-500 dark:text-neutral-400">Signal of “{w.homeSsid}” at this PC</div>
            <div class="num font-display text-3xl font-semibold tracking-tight">
              {best.signal}%{' '}
              <span class="text-base font-medium text-gray-500 dark:text-neutral-400">{signalWord(best.signal)}</span>
            </div>
          </div>
          <Stat label="Band" value={best.band || '—'} />
          <Stat
            label="Channel"
            value={best.channel ? String(best.channel) : '—'}
            hint={
              best.channel
                ? sameChannel
                  ? `${sameChannel} other network${sameChannel > 1 ? 's share' : ' shares'} it`
                  : 'No other network on it'
                : undefined
            }
          />
          <Stat label="Access points" value={String(home.length)} hint="Your router's radios heard here" />
        </div>
      ) : (
        <p class="mb-4 text-sm text-gray-500 dark:text-neutral-400">Your Wi-Fi isn't heard from this PC right now.</p>
      )}
      <svg width={W} height={H + top + 22} role="img" aria-label="Your Wi-Fi's signal at this PC over the last 7 days">
        {[0, 50, 100].map((v) => (
          <g>
            <line x1={LW} x2={LW + RW} y1={y(v)} y2={y(v)} class="stroke-gray-100 dark:stroke-neutral-800" />
            <text x={LW - 8} y={y(v) + 4} text-anchor="end" class="fill-gray-500 text-[11px] dark:fill-neutral-400">
              {v}%
            </text>
          </g>
        ))}
        {days
          .filter((t) => x(t) + 30 < LW + RW)
          .map((t) => (
            <text x={x(t) + 2} y={H + top + 18} class="fill-gray-500 text-[11px] dark:fill-neutral-400">
              {new Date(t).toLocaleDateString([], { weekday: 'short' })}
            </text>
          ))}
        <path
          d={d}
          fill="none"
          stroke-width={2}
          stroke-linejoin="round"
          class="stroke-brand-600 dark:stroke-brand-400"
        />
        {pts
          .filter((p) => p.signal != null)
          .map((p) => (
            <rect
              x={x(p.t) - 3}
              y={top}
              width={6}
              height={H}
              class="fill-transparent"
              onMouseMove={(e) =>
                tip.show(
                  e,
                  <>
                    <b class="font-semibold">
                      {fmtDay(p.t)}, {fmtTime(p.t)}
                    </b>
                    <br />
                    {p.signal}% · {signalWord(p.signal!)}
                  </>,
                )
              }
              onMouseLeave={tip.hide}
            />
          ))}
      </svg>
      {pts.filter((p) => p.signal != null).length < 3 && (
        <p class="mt-1 text-xs text-gray-500 dark:text-neutral-400">
          The line fills in with each scan (every {scanMinutes === 60 ? 'hour' : `${scanMinutes} minutes`}).
        </p>
      )}
    </div>
  );
}

function Stat({ label, value, hint }: { label: string; value: string; hint?: string }) {
  return (
    <div>
      <div class="text-xs text-gray-500 dark:text-neutral-400">{label}</div>
      <div class="num text-[15px] font-semibold">{value}</div>
      {hint && <div class="text-[11px] text-gray-500 dark:text-neutral-400">{hint}</div>}
    </div>
  );
}

/** Signal as four bars (with the number for screen readers and the tooltip). */
function Bars({ v }: { v: number }) {
  const n = v >= 80 ? 4 : v >= 60 ? 3 : v >= 40 ? 2 : 1;
  return (
    <svg width="16" height="12" viewBox="0 0 16 12" aria-label={`${v}% signal`}>
      {[0, 1, 2, 3].map((i) => (
        <rect
          x={i * 4}
          y={9 - i * 3}
          width={3}
          height={3 + i * 3}
          rx={0.5}
          class={i < n ? 'fill-gray-700 dark:fill-neutral-200' : 'fill-gray-200 dark:fill-neutral-700'}
        />
      ))}
    </svg>
  );
}

/** Networks this PC can hear: yours first, then anything suspicious, then the neighbors by signal. */
export function NearbyList({ w }: { w: Wifi }) {
  const pick = useHomeWifi();
  if (w.state === 'off' || w.state === 'unknown' || w.state === 'disabled')
    return (
      <p class="px-5 py-10 text-center text-sm text-gray-500 dark:text-neutral-400">
        {w.state === 'off' ? 'Wi-Fi is off on this PC.' : 'Not checked yet.'}
      </p>
    );
  // one row per network name (several access points can share one)
  const byName = new Map<string, Nearby[]>();
  w.nearby.forEach((n) =>
    byName.set(n.ssid + (n.suspicious ? '#s' + n.bssid : ''), [
      ...(byName.get(n.ssid + (n.suspicious ? '#s' + n.bssid : '')) ?? []),
      n,
    ]),
  );
  const rows = [...byName.values()].map((g) => g.reduce((a, b) => (b.signal > a.signal ? b : a)));
  return (
    <>
      {w.state === 'pick' && (
        <p class="border-b border-gray-100 bg-amber-50/60 px-5 py-3 text-xs text-amber-900 dark:border-neutral-800 dark:bg-amber-950/20 dark:text-amber-200">
          Which one is your Wi-Fi? Press “Mine” next to it, so the app can watch for copies of it.
        </p>
      )}
      <ul class="max-h-80 divide-y divide-gray-100 overflow-auto dark:divide-neutral-800">
        {rows.map((n) => (
          <li class="flex items-center gap-3 px-5 py-2.5 text-sm">
            <Bars v={n.signal} />
            <span class="min-w-0 flex-1">
              <span class="flex items-center gap-1.5">
                <span class={`truncate ${n.home || n.suspicious ? 'font-semibold' : ''}`}>
                  {n.ssid || <i class="text-gray-500 dark:text-neutral-400">Hidden network</i>}
                </span>
                {n.home && (
                  <span class="rounded bg-brand-50 px-1.5 py-px text-[10px] font-bold tracking-wide text-brand-700 dark:bg-brand-950 dark:text-brand-300">
                    YOURS
                  </span>
                )}
                {n.suspicious && (
                  <span class="inline-flex items-center gap-0.5 rounded bg-rose-50 px-1.5 py-px text-[10px] font-semibold text-rose-700 dark:bg-rose-950 dark:text-rose-300">
                    <Icon name="warn" class="size-3" />
                    Possible fake
                  </span>
                )}
              </span>
              <span class="num block text-xs text-gray-500 dark:text-neutral-400">
                {[n.band, n.channel ? `channel ${n.channel}` : '', n.suspicious ? n.bssid : '']
                  .filter(Boolean)
                  .join(' · ')}
              </span>
            </span>
            <span
              title={n.auth === 'Open' ? 'No password' : n.auth}
              class={n.auth === 'Open' ? 'text-amber-600 dark:text-amber-400' : 'text-gray-500 dark:text-neutral-400'}
            >
              <Icon name={n.auth === 'Open' ? 'unlock' : 'lock'} class="size-3.5" />
            </span>
            {w.state === 'pick' && n.ssid && (
              <button
                class="rounded-md bg-gray-900 px-2 py-0.5 text-xs font-medium text-white hover:bg-gray-700 dark:bg-neutral-100 dark:text-neutral-900"
                onClick={() => pick.mutate(n.ssid)}
              >
                Mine
              </button>
            )}
          </li>
        ))}
      </ul>
    </>
  );
}
