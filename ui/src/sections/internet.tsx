// Internet tab cards: speed over time, what the internet sees (address and provider), who really answers this
// PC's DNS lookups (and, for a PC set to Mullvad's DNS, whether any skip it), and the router's own open services.
import {
  useAcceptDhcpServer,
  useCheckPorts,
  useOnlineCheck,
  useRouterNetworkCheck,
  useSpeedError,
  useSpeedTest,
} from '../data/api';
import { Icon } from '../components/icons';
import { useTip } from '../components/tip';
import { ago, fmtDate, fmtDay, fmtTime, label, type Dashboard, type Device, type SpeedPoint } from '../data/lib';
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import type { ComponentChildren } from 'preact';

/** How long the built-in test takes: ping, then 10 s of download and 10 s of upload (network/speedtest.rs). */
const SPEED_SECONDS = 22;

export const card =
  'rounded-xl border border-gray-200/70 bg-white shadow-sm shadow-gray-900/[0.03] dark:border-neutral-800 dark:bg-neutral-900 dark:shadow-none';
const btn =
  'inline-flex h-7 items-center gap-1.5 rounded-md border border-gray-200 bg-white px-2.5 text-xs font-medium hover:bg-gray-50 disabled:opacity-60 dark:border-neutral-700 dark:bg-neutral-900 dark:hover:bg-neutral-800';
const inTauri = '__TAURI_INTERNALS__' in window;
/** A failed command's message (the app sends plain strings). */
export const errText = (e: unknown) => String((e as Error)?.message ?? e);

function CardHead({ title, children }: { title: string; children?: ComponentChildren }) {
  return (
    <div class="flex items-center justify-between gap-3 border-b border-gray-100 px-5 py-3 dark:border-neutral-800">
      <span class="text-sm font-semibold">{title}</span>
      {children}
    </div>
  );
}

function Status({ tone, children }: { tone: 'good' | 'bad' | 'idle'; children: ComponentChildren }) {
  const c = {
    good: 'bg-emerald-50 text-emerald-700 dark:bg-emerald-950 dark:text-emerald-400',
    bad: 'bg-rose-100 text-rose-700 dark:bg-rose-900/50 dark:text-rose-300',
    idle: 'bg-gray-100 text-gray-500 dark:bg-neutral-800 dark:text-neutral-400',
  }[tone];
  return <span class={`grid size-8 shrink-0 place-items-center rounded-full ${c}`}>{children}</span>;
}

// ---------- speed ----------
export function SpeedCard({ data }: { data: Dashboard }) {
  const test = useSpeedTest();
  const error = useSpeedError();
  // The app says when the running test started, so the countdown carries on across tabs, after reopening
  // the window, and for the nightly test. (Pending covers the moment before the app reports it.)
  const started = data.speedStarted ?? (test.isPending ? test.submittedAt : null);
  const running = started != null;
  const [now, setNow] = useState(Date.now());
  useEffect(() => {
    if (!running) return;
    setNow(Date.now());
    const id = setInterval(() => setNow(Date.now()), 250);
    return () => clearInterval(id);
  }, [running]);
  const left = started != null ? Math.ceil(SPEED_SECONDS - (now - started) / 1000) : 0;
  const pts = data.speed;
  const last = pts[pts.length - 1];
  return (
    <div class={card}>
      <CardHead title="Internet speed">
        <button class={btn} disabled={running || !inTauri} onClick={() => test.mutate()}>
          <Icon name="gauge" class={`size-3.5 ${running ? 'animate-pulse' : ''}`} />
          {running ? left > 0 ? <span class="num">Testing… {left} s left</span> : 'Finishing…' : 'Test now'}
        </button>
      </CardHead>
      {running && (
        <div
          class="h-1 bg-gray-100 dark:bg-neutral-800"
          role="progressbar"
          aria-label="Speed test progress"
          aria-valuemin={0}
          aria-valuemax={SPEED_SECONDS}
          aria-valuenow={Math.min(SPEED_SECONDS, SPEED_SECONDS - Math.max(0, left))}
        >
          <div
            class="h-full bg-brand-600 transition-[width] duration-300 ease-linear dark:bg-brand-400"
            style={{ width: `${Math.min(100, ((now - (started ?? now)) / 1000 / SPEED_SECONDS) * 100)}%` }}
          />
        </div>
      )}
      <div class="p-5">
        {last ? (
          <>
            <div class="mb-3 flex flex-wrap items-end gap-x-8 gap-y-2">
              <div>
                <div class="flex items-center gap-1.5 text-xs text-gray-500 dark:text-neutral-400">
                  <i class="inline-block h-0.5 w-3 rounded bg-brand-600 dark:bg-brand-400" />
                  Download
                </div>
                <div>
                  <span class="num font-display text-3xl font-semibold tracking-tight">{Math.round(last.mbps)}</span>{' '}
                  <span class="text-sm text-gray-500 dark:text-neutral-400">Mbps</span>
                </div>
              </div>
              <div>
                <div class="flex items-center gap-1.5 text-xs text-gray-500 dark:text-neutral-400">
                  <i class="inline-block h-0.5 w-3 rounded bg-amber-500 dark:bg-amber-400" />
                  Upload
                </div>
                {last.up != null ? (
                  <div>
                    <span class="num font-display text-3xl font-semibold tracking-tight">{Math.round(last.up)}</span>{' '}
                    <span class="text-sm text-gray-500 dark:text-neutral-400">Mbps</span>
                  </div>
                ) : (
                  <div class="pt-2 pb-1 text-sm text-gray-500 dark:text-neutral-400">Not measured yet</div>
                )}
              </div>
              {last.ping != null && (
                <div>
                  <div class="text-xs text-gray-500 dark:text-neutral-400">Ping</div>
                  <div>
                    <span class="num font-display text-3xl font-semibold tracking-tight">{Math.round(last.ping)}</span>{' '}
                    <span class="text-sm text-gray-500 dark:text-neutral-400">ms</span>
                    {last.jitter != null && (
                      <span
                        class="ml-1.5 text-xs text-gray-500 dark:text-neutral-400"
                        title="How much the delay varies. Low is good for calls and games."
                      >
                        ±{last.jitter}
                      </span>
                    )}
                  </div>
                </div>
              )}
            </div>
            <SpeedChart pts={pts} />
            {pts.length < 2 && (
              <p class="mt-1 text-xs text-gray-500 dark:text-neutral-400">
                One test so far. A test runs every night, and the lines build up from there.
              </p>
            )}
          </>
        ) : (
          <p class="text-sm text-gray-500 dark:text-neutral-400">
            {data.settings.speedTest
              ? 'The first test runs tonight, or press Test now. It takes about 25 seconds.'
              : 'The nightly speed test is off (Settings).'}
          </p>
        )}
        {error && !running && <p class="mt-2 text-xs text-rose-600">The test didn't finish: {error}</p>}
        {last && (
          <p class="mt-2 text-xs text-gray-500 dark:text-neutral-400">
            {fmtDay(last.t)}, {fmtTime(last.t)}
            {last.server ? ` · server ${last.server}` : ''}
          </p>
        )}
        <p class="mt-3 text-xs text-gray-500 dark:text-neutral-400">
          Measured from this PC with Cloudflare's free speed test. On Wi-Fi it can read lower than your internet plan; a
          cable shows what the line itself delivers.
        </p>
      </div>
    </div>
  );
}

function SpeedChart({ pts }: { pts: SpeedPoint[] }) {
  const ref = useRef<HTMLDivElement>(null);
  const [W, setW] = useState(500);
  useLayoutEffect(() => {
    const ro = new ResizeObserver(([e]) => setW(Math.floor(e.contentRect.width)));
    if (ref.current) ro.observe(ref.current);
    return () => ro.disconnect();
  }, []);
  const tip = useTip();
  const H = 90,
    L = 36,
    top = 6;
  const step = [10, 25, 50, 100, 250, 500].find((s) => Math.max(...pts.map((p) => p.mbps)) / s <= 4) ?? 1000;
  const max = Math.ceil((Math.max(...pts.map((p) => Math.max(p.mbps, p.up ?? 0))) * 1.1) / step) * step;
  const t0 = pts[0].t,
    t1 = pts[pts.length - 1].t;
  const x = (t: number) => (t1 === t0 ? (L + W - 10) / 2 : L + ((t - t0) / (t1 - t0)) * (W - L - 10));
  const y = (v: number) => top + H - (v / max) * H;
  const d = pts.map((p, i) => `${i ? 'L' : 'M'}${x(p.t).toFixed(1)},${y(p.mbps).toFixed(1)}`).join('');
  const ups = pts.filter((p) => p.up != null);
  const du = ups.map((p, i) => `${i ? 'L' : 'M'}${x(p.t).toFixed(1)},${y(p.up!).toFixed(1)}`).join('');
  return (
    <div ref={ref}>
      <svg width={W} height={H + top + 20} role="img" aria-label="Download speed at each weekly test">
        {Array.from({ length: Math.round(max / step) + 1 }, (_, i) => i * step).map((v) => (
          <g>
            <line x1={L} x2={W - 10} y1={y(v)} y2={y(v)} class="stroke-gray-100 dark:stroke-neutral-800" />
            <text x={L - 6} y={y(v) + 4} text-anchor="end" class="fill-gray-500 text-[11px] dark:fill-neutral-400">
              {Math.round(v)}
            </text>
          </g>
        ))}
        <text
          x={t1 === t0 ? x(t0) : L}
          y={H + top + 16}
          text-anchor={t1 === t0 ? 'middle' : 'start'}
          class="fill-gray-500 text-[11px] dark:fill-neutral-400"
        >
          {fmtDate(t0)}
        </text>
        <text
          x={W - 10}
          y={H + top + 16}
          text-anchor="end"
          display={t1 === t0 ? 'none' : undefined}
          class="fill-gray-500 text-[11px] dark:fill-neutral-400"
        >
          {fmtDate(t1)}
        </text>
        <path
          d={d}
          fill="none"
          stroke-width={2}
          stroke-linejoin="round"
          class="stroke-brand-600 dark:stroke-brand-400"
        />
        {du && (
          <path
            d={du}
            fill="none"
            stroke-width={2}
            stroke-linejoin="round"
            class="stroke-amber-500 dark:stroke-amber-400"
          />
        )}
        {ups.map((p) => (
          <circle
            cx={x(p.t)}
            cy={y(p.up!)}
            r={4}
            class="fill-amber-500 stroke-white stroke-2 dark:fill-amber-400 dark:stroke-neutral-900"
          />
        ))}
        {pts.map((p) => (
          <g
            onMouseMove={(e) =>
              tip.show(
                e,
                <>
                  <b class="font-semibold">
                    {fmtDay(p.t)}, {fmtTime(p.t)}
                  </b>
                  <br />
                  Download {Math.round(p.mbps)} Mbps
                  {p.up != null ? (
                    <>
                      <br />
                      Upload {Math.round(p.up)} Mbps
                    </>
                  ) : null}
                  {p.ping != null ? (
                    <>
                      <br />
                      Ping {Math.round(p.ping)} ms
                    </>
                  ) : null}
                </>,
              )
            }
            onMouseLeave={tip.hide}
          >
            <circle
              cx={x(p.t)}
              cy={y(p.mbps)}
              r={4}
              class="fill-brand-600 stroke-white stroke-2 dark:fill-brand-400 dark:stroke-neutral-900"
            />
            <rect x={x(p.t) - 10} y={top} width={20} height={H} class="fill-transparent" />
          </g>
        ))}
      </svg>
    </div>
  );
}

// ---------- what the internet sees + private DNS ----------
export function PrivacyCard({ data }: { data: Dashboard }) {
  const o = data.online;
  const check = useOnlineCheck();
  const mullvadSet = data.dns.some((d) => d.includes('Mullvad'));
  const dnsOk = o.dnsMullvad;
  const others = o.dnsServers.filter((d) => !d.mullvad);
  const answeredBy = [...new Set(o.dnsServers.map((d) => d.organization || d.name))].join(', ');
  return (
    <div class={card}>
      <CardHead title="What the internet sees">
        <span class="flex items-center gap-3">
          {o.checked && <span class="text-xs text-gray-500 dark:text-neutral-400">Checked {ago(o.checked)}</span>}
          <button class={btn} disabled={check.isPending || !inTauri} onClick={() => check.mutate()}>
            <Icon name="refresh" class={`size-3.5 ${check.isPending ? 'spin' : ''}`} />
            {check.isPending ? 'Checking' : 'Check now'}
          </button>
        </span>
      </CardHead>
      {check.isError && (
        <p
          role="alert"
          class="border-b border-rose-100 bg-rose-50/70 px-5 py-2 text-xs text-rose-800 dark:border-rose-900/40 dark:bg-rose-950/30 dark:text-rose-200"
        >
          The check didn't run: {errText(check.error)}
        </p>
      )}
      {!o.checked ? (
        <p class="px-5 py-8 text-center text-sm text-gray-500 dark:text-neutral-400">
          {data.settings.onlineChecks
            ? 'The first check runs after the next scan.'
            : 'The privacy check is off (Settings).'}
        </p>
      ) : (
        <div class="divide-y divide-gray-100 dark:divide-neutral-800">
          <div class="flex items-start gap-3 px-5 py-4">
            <Status tone={dnsOk == null ? 'idle' : dnsOk || !mullvadSet ? 'good' : 'bad'}>
              <Icon name={dnsOk === false && mullvadSet ? 'warn' : 'shield'} class="size-4" />
            </Status>
            <div class="min-w-0 text-sm">
              <div class="font-semibold">
                {dnsOk == null
                  ? 'DNS lookups not checked'
                  : dnsOk
                    ? 'Your lookups go to Mullvad, privately'
                    : mullvadSet
                      ? 'Some lookups skip Mullvad'
                      : `Your lookups are answered by ${answeredBy || 'an unknown server'}`}
              </div>
              <div class="text-xs text-gray-500 dark:text-neutral-400">
                {dnsOk
                  ? `Answered by ${[...new Set(o.dnsServers.map((d) => d.name))].join(', ')}. Your internet provider can't see which websites you look up.`
                  : dnsOk === false
                    ? mullvadSet
                      ? `Answered by ${[...new Set(others.map((d) => d.organization || d.name))].join(', ')}. Something (a VPN, browser setting or app) is going around your Mullvad setting.`
                      : 'Whoever answers your lookups can see which websites you visit. Encrypted DNS (DNS over HTTPS) keeps your internet provider from seeing them.'
                    : 'Runs once a day.'}
              </div>
            </div>
          </div>
          <div class="flex items-start gap-3 px-5 py-4">
            <Status tone={o.provider ? 'good' : 'idle'}>
              <Icon name="globe" class="size-4" />
            </Status>
            <div class="min-w-0 flex-1 text-sm">
              <div class="font-semibold">{o.provider ?? 'Unknown provider'}</div>
              <div class="num selectable text-xs text-gray-500 dark:text-neutral-400">
                {[o.publicIp, o.location].filter(Boolean).join(' · ')}
              </div>
              {o.changes.length > 1 && (
                <details class="mt-2 text-xs">
                  <summary class="cursor-pointer text-gray-500 hover:text-gray-800 dark:text-neutral-400 dark:hover:text-neutral-200">
                    Earlier addresses ({o.changes.length - 1})
                  </summary>
                  <ul class="num mt-1 space-y-0.5 text-gray-500 dark:text-neutral-400">
                    {o.changes.slice(1).map((c) => (
                      <li>
                        {c.ip} · {c.provider} · until {fmtDate(o.changes[o.changes.indexOf(c) - 1].t)}
                      </li>
                    ))}
                  </ul>
                </details>
              )}
            </div>
          </div>
          {o.error && <p class="px-5 py-3 text-xs text-amber-700 dark:text-amber-300">{o.error}</p>}
        </div>
      )}
      <p class="border-t border-gray-100 px-5 py-2.5 text-[11px] text-gray-500 dark:border-neutral-800 dark:text-neutral-400">
        A new address now and then is normal; a different provider is worth a look.
      </p>
    </div>
  );
}

// ---------- router ----------
export function RouterCard({ data }: { data: Dashboard }) {
  const r: Device | undefined = data.devices.find((d) => d.ip === data.status.router);
  const check = useCheckPorts();
  const net = useRouterNetworkCheck();
  const busy = check.isPending || net.isPending;
  const failed = check.isError ? check.error : net.isError ? net.error : null;
  const risky = r?.ports?.filter((p) => p.risky) ?? [];
  const run = () => {
    if (r) check.mutate(r.mac);
    net.mutate();
  };
  return (
    <div class={card}>
      <CardHead title="Your router">
        <button class={btn} disabled={busy || !inTauri} onClick={run}>
          <Icon name="refresh" class={`size-3.5 ${busy ? 'spin' : ''}`} />
          {busy ? 'Checking' : 'Check now'}
        </button>
      </CardHead>
      {failed && (
        <p
          role="alert"
          class="border-b border-rose-100 bg-rose-50/70 px-5 py-2 text-xs text-rose-800 dark:border-rose-900/40 dark:bg-rose-950/30 dark:text-rose-200"
        >
          The check didn't finish: {errText(failed)}
        </p>
      )}
      <div class="divide-y divide-gray-100 text-sm dark:divide-neutral-800">
        <RouterPart title="Its own services" when={r?.portsChecked}>
          <div class="num selectable mb-2 text-xs text-gray-500 dark:text-neutral-400">
            {data.status.router}
            {r ? ` · ${r.mac}` : ''}
          </div>
          {!r?.ports ? (
            <p class="text-gray-500 dark:text-neutral-400">Not checked yet.</p>
          ) : (
            <>
              <p class={`mb-3 font-medium ${risky.length ? 'text-rose-700 dark:text-rose-300' : ''}`}>
                {risky.length
                  ? `${risky.length} risky service${risky.length > 1 ? 's' : ''} open on your router`
                  : 'No risky services open on your router'}
              </p>
              <ul class="space-y-2.5">
                {r.ports.map((p) => (
                  <li class="flex gap-3">
                    <span class="num w-12 shrink-0 text-xs text-gray-500 dark:text-neutral-400">{p.port}</span>
                    <span class="min-w-0">
                      <span class={`block font-medium ${p.risky ? 'text-rose-700 dark:text-rose-300' : ''}`}>
                        {p.service}
                      </span>
                      {p.note && <span class="block text-xs text-gray-500 dark:text-neutral-400">{p.note}</span>}
                    </span>
                  </li>
                ))}
              </ul>
            </>
          )}
          <p class="mt-3 text-xs text-gray-500 dark:text-neutral-400">
            Checked daily from inside your home. Firmware and WPS can only be seen on the router's admin page.
          </p>
        </RouterPart>
        <PortOpenings data={data} />
        <Handout data={data} />
      </div>
    </div>
  );
}

function RouterPart({ title, when, children }: { title: string; when?: number | null; children: ComponentChildren }) {
  return (
    <section class="px-5 py-4">
      <h3 class="mb-2 flex items-baseline justify-between gap-3 text-xs font-semibold tracking-wide text-gray-500 uppercase dark:text-neutral-400">
        {title}
        {when ? <span class="font-normal tracking-normal normal-case">checked {ago(when)}</span> : null}
      </h3>
      {children}
    </section>
  );
}

// devices keep their last address: the one seen most recently is the one there now
const nameAt = (data: Dashboard, ip: string) => {
  const d = data.devices.filter((x) => x.ip === ip).sort((a, b) => (b.lastSeen ?? 0) - (a.lastSeen ?? 0))[0];
  return d ? label(d) : ip;
};

/** Ports devices asked the router to open to the internet (UPnP). */
function PortOpenings({ data }: { data: Dashboard }) {
  const u = data.upnp;
  return (
    <RouterPart title="Ports opened by devices" when={u.checked}>
      {u.state === 'off' ? (
        <p>
          Your router didn't answer a UPnP search, so it most likely doesn't let devices open ports by themselves (UPnP
          looks off). If you turned UPnP on, press Check now.
        </p>
      ) : u.state === 'error' ? (
        <p class="text-gray-500 dark:text-neutral-400">Couldn't ask the router: {u.error}</p>
      ) : u.state !== 'ok' ? (
        <p class="text-gray-500 dark:text-neutral-400">Not checked yet. It runs after the next scan.</p>
      ) : !u.maps.length ? (
        <p>None open. Devices are allowed to open ports (UPnP is on), but none has.</p>
      ) : (
        <ul class="space-y-2.5">
          {u.maps.map((m) => (
            <li class="flex gap-3">
              <span class="num w-12 shrink-0 text-xs text-gray-500 dark:text-neutral-400">{m.externalPort}</span>
              <span class="min-w-0">
                <span class="block font-medium">
                  {nameAt(data, m.internalClient)}
                  {!m.enabled && <span class="font-normal text-gray-500 dark:text-neutral-400"> · paused</span>}
                </span>
                <span class="num block text-xs text-gray-500 dark:text-neutral-400">
                  {m.protocol} {m.externalPort} → {m.internalClient}:{m.internalPort}
                  {m.description ? ` · “${m.description}”` : ''}
                </span>
              </span>
            </li>
          ))}
        </ul>
      )}
      <p class="mt-3 text-xs text-gray-500 dark:text-neutral-400">
        Devices can ask the router to open a port to the internet. Game consoles and video calls do this on purpose;
        you're told when a device opens a new one.
      </p>
    </RouterPart>
  );
}

/** Who hands out addresses on the network (only the router should), and the DNS it gives out. */
function Handout({ data }: { data: Dashboard }) {
  const h = data.dhcp,
    router = data.status.router;
  const accept = useAcceptDhcpServer();
  const others = h.servers.filter((s) => s !== router);
  return (
    <RouterPart title="Who hands out addresses" when={h.checked}>
      {h.state === 'rogue' ? (
        <>
          <p class="font-medium text-rose-700 dark:text-rose-300">
            Besides your router, {others.map((ip) => `${nameAt(data, ip)} (${ip})`).join(' and ')} answered. Devices
            that take an address from it can be redirected.
          </p>
          <p class="mt-2 text-xs text-gray-500 dark:text-neutral-400">
            If you set one up on purpose (a Pi-hole or a NAS), say so and it won't alert again:
          </p>
          <div class="mt-1.5 flex flex-wrap gap-2">
            {others.map((ip) => (
              <button class={btn} disabled={accept.isPending || !inTauri} onClick={() => accept.mutate(ip)}>
                {nameAt(data, ip)} is mine
              </button>
            ))}
          </div>
          {accept.isError && (
            <p role="alert" class="mt-1 text-xs text-rose-700 dark:text-rose-300">
              {errText(accept.error)}
            </p>
          )}
        </>
      ) : h.state === 'ok' ? (
        <p>Only your router answered, as it should.</p>
      ) : h.state === 'unavailable' ? (
        <p class="text-gray-500 dark:text-neutral-400">
          No answer reached this PC this time, so it couldn't tell. It tries again within the hour.
        </p>
      ) : h.state === 'error' ? (
        <p class="text-gray-500 dark:text-neutral-400">Couldn't check: {h.error}</p>
      ) : (
        <p class="text-gray-500 dark:text-neutral-400">Not checked yet. It runs after the next scan.</p>
      )}
      <dl class="mt-2 space-y-1 text-xs text-gray-500 dark:text-neutral-400">
        {h.dns.length > 0 && (
          <div>
            <dt class="inline">Router tells devices to use DNS: </dt>
            <dd class="num selectable inline">{h.dns.join(', ')}</dd>
          </div>
        )}
        {h.pcServer && (
          <div>
            <dt class="inline">This PC got its address from: </dt>
            <dd class="num inline">
              {h.pcServer === router ? 'the router' : `${nameAt(data, h.pcServer)} (${h.pcServer})`}
            </dd>
          </div>
        )}
      </dl>
      <p class="mt-3 text-xs text-gray-500 dark:text-neutral-400">
        Asked once an hour. A second device handing out addresses, or the router's DNS changing on its own, can mean
        someone is redirecting your traffic.
      </p>
    </RouterPart>
  );
}
