// Device detail panel: slides in from the right when a device is clicked. Esc or the backdrop closes it.
// Everything here is about one device: when it's usually on, its week, its open services, its addresses.
import { useEffect, useRef, useState } from 'preact/hooks';
import type { ComponentChildren } from 'preact';
import { useCheckPorts, useForget, useIpHistory, useMarkKnown, useWatch } from '../data/api';
import { Icon } from '../components/icons';
import {
  DAY,
  HOUR,
  MIN,
  ago,
  offGaps,
  deviceStats,
  dur,
  fmtDate,
  fmtHour,
  fmtTime,
  isPrivateMac,
  kind,
  label,
  shortVendor,
  type Device,
  type Presence,
} from '../data/lib';
import { useTip } from '../components/tip';
import { errText } from './internet';

/** A floating panel on the right: as tall as what it shows, scrolling only when that is taller than the window. */
export const PANEL =
  'drawer-in absolute top-3 right-3 flex max-h-[calc(100%-1.5rem)] w-[440px] max-w-[calc(100%-1.5rem)] flex-col overflow-y-auto rounded-2xl border border-gray-200 bg-gray-50 shadow-2xl outline-none dark:border-neutral-800 dark:bg-neutral-950';

export function DeviceDetails({ d, p, now, onClose }: { d: Device; p: Presence; now: number; onClose: () => void }) {
  const panel = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const prev = document.activeElement as HTMLElement | null;
    panel.current?.focus();
    const key = (e: KeyboardEvent) => e.key === 'Escape' && onClose();
    addEventListener('keydown', key);
    return () => {
      removeEventListener('keydown', key);
      prev?.focus();
    };
  }, []);
  const [k, typeName] = kind(d);
  const st = deviceStats(d.mac, p);
  const on = p.onlineNow(d.mac),
    since = p.onlineSince(d.mac);
  const watch = useWatch(),
    known = useMarkKnown();
  const watching = watch.isPending ? !!watch.variables?.on : d.watch;
  const isPc = d.mac === 'THIS-PC';
  return (
    <div class="fixed inset-0 z-40">
      <div class="drawer-fade absolute inset-0 bg-gray-950/20 dark:bg-black/50" onClick={onClose} />
      <div ref={panel} tabIndex={-1} role="dialog" aria-modal="true" aria-label={`${label(d)} details`} class={PANEL}>
        {/* header */}
        <div class="sticky top-0 z-10 flex items-start gap-3 rounded-t-2xl border-b border-gray-200 bg-white/95 px-6 py-5 backdrop-blur dark:border-neutral-800 dark:bg-neutral-900/95">
          <div class="grid size-11 shrink-0 place-items-center rounded-xl bg-gray-100 text-gray-500 dark:bg-neutral-800 dark:text-neutral-400">
            <Icon name={k} class="size-5" />
          </div>
          <div class="min-w-0 flex-1">
            <div class="flex items-center gap-2">
              <h2 class="truncate text-lg font-semibold tracking-tight">{label(d)}</h2>
              {d.isNew && (
                <span class="rounded bg-brand-50 px-1.5 py-px text-[10px] font-bold tracking-wide text-brand-700 dark:bg-brand-950 dark:text-brand-300">
                  NEW
                </span>
              )}
            </div>
            <div class="truncate text-[13px] text-gray-500 dark:text-neutral-400">
              {[typeName, d.nickname ? d.name : null, d.vendor && !isPc ? shortVendor(d.vendor) : null]
                .filter(Boolean)
                .join(' · ')}
            </div>
            <div class="mt-1.5 text-[13px]">
              {on ? (
                <span class="inline-flex items-center gap-1.5">
                  <i class="size-2 rounded-full bg-good" />
                  Online{since && since > (p.scans[0]?.t ?? 0) ? ` since ${fmtTime(since)}` : ''}
                </span>
              ) : (
                <span class="inline-flex items-center gap-1.5 text-gray-500 dark:text-neutral-400">
                  <i class="size-2 rounded-full bg-gray-300 dark:bg-neutral-700" />
                  Last seen {ago(d.lastSeen ?? 0)}
                </span>
              )}
            </div>
          </div>
          <button
            class="rounded-md p-1.5 text-gray-500 dark:text-neutral-400 transition-colors hover:bg-gray-100 hover:text-gray-700 dark:hover:bg-neutral-800 dark:hover:text-neutral-200"
            aria-label="Close"
            onClick={onClose}
          >
            <Icon name="x" />
          </button>
        </div>

        <div class="flex flex-col gap-5 px-6 py-5">
          {d.isNew && (
            <div class="flex items-center justify-between gap-3 rounded-lg border border-amber-200/80 bg-amber-50/60 px-4 py-3 text-sm dark:border-amber-900/50 dark:bg-amber-950/20">
              <span>
                First joined {fmtDate(d.firstSeen ?? 0)}, {fmtTime(d.firstSeen ?? 0)}. Do you know it?
              </span>
              <button
                class="shrink-0 rounded-md bg-gray-900 px-2.5 py-1 text-xs font-medium text-white hover:bg-gray-700 dark:bg-neutral-100 dark:text-neutral-900"
                onClick={() => known.mutate(d.mac)}
              >
                That's mine
              </button>
            </div>
          )}

          {!isPc && (
            <label class="flex cursor-pointer items-center justify-between gap-4 rounded-lg border border-gray-200/70 bg-white px-4 py-3 dark:border-neutral-800 dark:bg-neutral-900">
              <span class="flex items-center gap-3">
                <Icon name="bell" class="size-4 text-gray-500 dark:text-neutral-400" />
                <span>
                  <span class="block text-sm font-medium">Tell me when it joins</span>
                  <span class="block text-xs text-gray-500 dark:text-neutral-400">
                    A notification each time it comes back on the Wi-Fi
                  </span>
                </span>
              </span>
              <Switch
                on={watching}
                onChange={(v) => watch.mutate({ mac: d.mac, on: v })}
                label="Tell me when it joins"
              />
            </label>
          )}

          <div class="grid grid-cols-2 gap-3">
            <Fact label="Days on the Wi-Fi" value={`${st.days} of 7`} hint="This week" />
            <Fact label="Time on the Wi-Fi" value={st.online ? dur(st.online) : '—'} hint="This week" />
            <Fact label="Usually on" value={st.usual ?? 'No pattern yet'} hint="Half the days or more" small />
            <Fact
              label="First seen"
              value={fmtDate(d.firstSeen ?? 0)}
              hint={`${Math.max(1, Math.round((now - (d.firstSeen ?? now)) / DAY))} days ago`}
              small
            />
          </div>

          <Block title="When it's usually on" note="Share of days, by hour">
            <HourProfile hours={st.hours} />
          </Block>

          <Block
            title="Last 7 days"
            action={
              <span class="flex items-center gap-1.5 text-xs text-gray-500 dark:text-neutral-400">
                <i class="hatch inline-block h-2 w-3 rounded-sm ring-1 ring-gray-200 dark:ring-neutral-700" />
                PC off, no scans
              </span>
            }
          >
            <Week mac={d.mac} p={p} now={now} />
          </Block>

          {!isPc && <Services d={d} />}

          <Block title="Addresses">
            <Addresses d={d} />
          </Block>

          {!isPc && <Forget d={d} onDone={onClose} />}
        </div>
      </div>
    </div>
  );
}

export function Switch({ on, onChange, label }: { on: boolean; onChange: (v: boolean) => void; label: string }) {
  return (
    <button
      role="switch"
      aria-checked={on}
      aria-label={label}
      onClick={(e) => {
        e.preventDefault();
        onChange(!on);
      }}
      class={`relative h-5 w-9 shrink-0 rounded-full transition-colors ${on ? 'bg-brand-600 dark:bg-brand-500' : 'bg-gray-300 dark:bg-neutral-700'}`}
    >
      <span
        class={`absolute top-0.5 size-4 rounded-full bg-white shadow transition-all ${on ? 'left-4.5' : 'left-0.5'}`}
      />
    </button>
  );
}

function Fact({ label, value, hint, small }: { label: string; value: string; hint: string; small?: boolean }) {
  return (
    <div class="rounded-lg border border-gray-200/70 bg-white px-4 py-3 dark:border-neutral-800 dark:bg-neutral-900">
      <div class="text-xs text-gray-500 dark:text-neutral-400">{label}</div>
      <div class={`num mt-0.5 font-semibold tracking-tight ${small ? 'text-[15px]' : 'text-xl'}`}>{value}</div>
      <div class="text-[11px] text-gray-500 dark:text-neutral-400">{hint}</div>
    </div>
  );
}

function Block({
  title,
  note,
  children,
  action,
}: {
  title: string;
  note?: string;
  children: ComponentChildren;
  action?: ComponentChildren;
}) {
  return (
    <section>
      <div class="mb-2 flex items-baseline justify-between gap-3">
        <h3 class="text-sm font-semibold">{title}</h3>
        {action ?? <span class="text-xs text-gray-500 dark:text-neutral-400">{note}</span>}
      </div>
      <div class="rounded-lg border border-gray-200/70 bg-white p-4 dark:border-neutral-800 dark:bg-neutral-900">
        {children}
      </div>
    </section>
  );
}

/** 24 bars, one per hour: how often the device is on at that hour. One color, darker = more often. */
function HourProfile({ hours }: { hours: number[] }) {
  const tip = useTip();
  const W = 390,
    H = 64,
    bw = W / 24;
  return (
    <svg
      viewBox={`0 0 ${W} ${H + 18}`}
      class="w-full"
      role="img"
      aria-label="How often it is on the Wi-Fi at each hour of the day"
    >
      {hours.map((v, h) => {
        const bh = Math.max(2, v * H);
        return (
          <g
            onMouseMove={(e) =>
              tip.show(
                e,
                <>
                  <b class="font-semibold">
                    {fmtHour(h)}–{fmtHour((h + 1) % 24)}
                  </b>
                  <br />
                  On {Math.round(v * 100)}% of days
                </>,
              )
            }
            onMouseLeave={tip.hide}
          >
            <rect x={h * bw} y={0} width={bw} height={H} class="fill-transparent" />
            <rect
              x={h * bw + 1}
              y={H - bh}
              width={bw - 2}
              height={bh}
              rx={2}
              class={
                v === 0
                  ? 'fill-gray-100 dark:fill-neutral-800'
                  : v < 0.34
                    ? 'fill-seq-2'
                    : v < 0.67
                      ? 'fill-seq-4'
                      : 'fill-seq-6'
              }
            />
          </g>
        );
      })}
      {[0, 6, 12, 18].map((h) => (
        <text x={h * bw + 1} y={H + 14} class="fill-gray-500 text-[10px] dark:fill-neutral-400">
          {fmtHour(h)}
        </text>
      ))}
    </svg>
  );
}

/** Seven rows (days) of 24 hours, filled where the device was on. */
function Week({ mac, p, now }: { mac: string; p: Presence; now: number }) {
  const tip = useTip();
  const on = p.present.get(mac) ?? [];
  const start = new Date(now - 6 * DAY);
  start.setHours(0, 0, 0, 0);
  const W = 390,
    LW = 34,
    RW = W - LW,
    RH = 16;
  const x = (t: number, day: number) => LW + ((t - day) / DAY) * RW;
  const rows = Array.from({ length: 7 }, (_, i) => start.getTime() + i * DAY);
  const segs: [number, number][] = [];
  let s0: number | null = null;
  p.scans.forEach((s, i) => {
    const cont = on[i] && (s0 === null || s.t - p.scans[i - 1].t < p.gap);
    if (s0 !== null && !cont) {
      segs.push([s0, Math.min(p.scans[i - 1].t + p.every, now)]);
      s0 = null;
    }
    if (on[i] && s0 === null) s0 = s.t;
  });
  // the last stretch ends one scan after the last scan: after that the PC was off and nothing is known
  if (s0 !== null) segs.push([s0, Math.min(p.scans[p.scans.length - 1].t + p.every, now)]);
  const off = offGaps(p, start.getTime(), now);
  return (
    <svg
      viewBox={`0 0 ${W} ${7 * RH + 16}`}
      class="w-full"
      role="img"
      aria-label="When it was on the Wi-Fi each day this week"
    >
      <defs>
        <pattern id="wk-off" width="5" height="5" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
          <rect width="1.5" height="5" class="fill-gray-300 dark:fill-neutral-700" />
        </pattern>
      </defs>
      {rows.map((day, r) => (
        <g>
          <text x={0} y={r * RH + 11} class="fill-gray-500 text-[10px] dark:fill-neutral-400">
            {new Date(day).toLocaleDateString([], { weekday: 'short' })}
          </text>
          <rect
            x={LW}
            y={r * RH + 3}
            width={RW}
            height={RH - 6}
            rx={2}
            class="fill-gray-100 dark:fill-neutral-800/70"
          />
          {off
            .filter(([a, z]) => z > day && a < day + DAY)
            .map(([a, z]) => {
              const x1 = x(Math.max(a, day), day),
                x2 = x(Math.min(z, day + DAY), day);
              return (
                <rect
                  x={x1}
                  y={r * RH + 3}
                  width={Math.max(x2 - x1, 1)}
                  height={RH - 6}
                  fill="url(#wk-off)"
                  onMouseMove={(e) =>
                    tip.show(
                      e,
                      <>
                        No scans {fmtTime(a)} – {fmtTime(z)}
                        <br />
                        This PC was off or asleep
                      </>,
                    )
                  }
                  onMouseLeave={tip.hide}
                />
              );
            })}
          {segs
            .filter(([a, z]) => z > day && a < day + DAY)
            .map(([a, z]) => {
              const x1 = x(Math.max(a, day), day),
                x2 = Math.max(x(Math.min(z, day + DAY), day), x1 + 2);
              return (
                <rect
                  x={x1}
                  y={r * RH + 3}
                  width={x2 - x1}
                  height={RH - 6}
                  rx={2}
                  class="fill-brand-500 dark:fill-brand-400"
                  onMouseMove={(e) =>
                    tip.show(
                      e,
                      <>
                        {fmtTime(a)} – {z >= now - MIN ? 'now' : fmtTime(z)} · {dur(z - a)}
                      </>,
                    )
                  }
                  onMouseLeave={tip.hide}
                />
              );
            })}
        </g>
      ))}
      {[0, 6, 12, 18].map((h) => (
        <text x={LW + ((h * HOUR) / DAY) * RW} y={7 * RH + 13} class="fill-gray-500 text-[10px] dark:fill-neutral-400">
          {fmtHour(h)}
        </text>
      ))}
    </svg>
  );
}

function Services({ d }: { d: Device }) {
  const check = useCheckPorts();
  const busy = check.isPending;
  const ports = d.ports ?? null;
  const action = (
    <button
      class="inline-flex h-7 items-center gap-1.5 rounded-md border border-gray-200 bg-white px-2.5 text-xs font-medium hover:bg-gray-50 disabled:opacity-60 dark:border-neutral-700 dark:bg-neutral-900 dark:hover:bg-neutral-800"
      disabled={busy}
      onClick={() => check.mutate(d.mac)}
    >
      <Icon name="refresh" class={`size-3.5 ${busy ? 'spin' : ''}`} />
      {busy ? 'Checking…' : 'Check now'}
    </button>
  );
  return (
    <Block title="Open services" action={action}>
      {ports === null ? (
        <p class="text-sm text-gray-500 dark:text-neutral-400">
          Not checked yet. Each device is checked when it first joins and once a week (the router every day).
        </p>
      ) : !ports.length ? (
        <p class="flex items-center gap-2 text-sm">
          <Icon name="ok" class="size-4 text-good" />
          Nothing open. It doesn't accept connections from your network.
        </p>
      ) : (
        <ul class="-my-1 divide-y divide-gray-100 dark:divide-neutral-800">
          {ports
            .slice()
            .sort((a, b) => Number(b.risky) - Number(a.risky) || a.port - b.port)
            .map((o) => (
              <li class="flex items-start gap-3 py-2 text-sm">
                {o.risky ? (
                  <span class="mt-0.5 inline-flex shrink-0 items-center gap-1 rounded bg-rose-50 px-1.5 py-px text-[11px] font-semibold text-rose-700 dark:bg-rose-950 dark:text-rose-300">
                    <Icon name="warn" class="size-3" />
                    Risky
                  </span>
                ) : (
                  <span class="mt-0.5 inline-flex shrink-0 items-center gap-1 rounded bg-gray-100 px-1.5 py-px text-[11px] font-medium text-gray-600 dark:bg-neutral-800 dark:text-neutral-300">
                    Normal
                  </span>
                )}
                <span class="min-w-0">
                  <span class="font-medium">{o.service}</span>{' '}
                  <span class="num text-xs text-gray-500 dark:text-neutral-400">port {o.port}</span>
                  {o.note && <span class="block text-xs text-gray-500 dark:text-neutral-400">{o.note}</span>}
                  {(o.port === 80 || o.port === 8080) && (
                    <a
                      class="text-xs text-brand-700 hover:underline dark:text-brand-400"
                      href={`http://${d.ip}${o.port === 80 ? '' : ':' + o.port}/`}
                      target="_blank"
                      rel="noreferrer"
                    >
                      Open it
                    </a>
                  )}
                </span>
              </li>
            ))}
        </ul>
      )}
      {ports?.some((o) => o.risky) && (
        <p class="mt-3 rounded-md bg-rose-50/70 px-3 py-2 text-xs text-rose-800 dark:bg-rose-950/30 dark:text-rose-200">
          What to do: update the device's app or firmware, turn the feature off in its settings if you can, or move it
          to your guest Wi-Fi. Ask someone who knows networks if you're unsure.
        </p>
      )}
      {check.isError && (
        <p role="alert" class="mt-3 text-xs text-rose-700 dark:text-rose-300">
          The check didn't run: {errText(check.error)}
        </p>
      )}
      {d.portsChecked != null && (
        <p class="mt-3 text-[11px] text-gray-500 dark:text-neutral-400">Checked {ago(d.portsChecked)}</p>
      )}
    </Block>
  );
}

function Addresses({ d }: { d: Device }) {
  const q = useIpHistory(d.mac);
  const spans = q.data?.length ? q.data : [{ ip: d.ip, first: d.firstSeen ?? 0, last: d.lastSeen ?? 0 }];
  return (
    <div class="text-sm">
      <ul class="flex flex-col gap-1.5">
        {spans.map((s, i) => (
          <li class="flex items-baseline justify-between gap-3">
            <span class="num selectable font-medium">
              {s.ip}
              {i === 0 && <span class="ml-2 text-xs font-normal text-gray-500 dark:text-neutral-400">now</span>}
            </span>
            <span class="num text-xs text-gray-500 dark:text-neutral-400">
              {fmtDate(s.first)}
              {fmtDate(s.first) !== fmtDate(s.last) ? ` – ${fmtDate(s.last)}` : ''}
            </span>
          </li>
        ))}
      </ul>
      {d.mac !== 'THIS-PC' && (
        <p class="mt-3 border-t border-gray-100 pt-3 text-xs text-gray-500 dark:border-neutral-800 dark:text-neutral-400">
          Hardware address <span class="num font-medium text-gray-700 dark:text-neutral-300">{d.mac}</span>
          {isPrivateMac(d.mac) && (
            <span class="block mt-1">
              This is a private address the device made up, so the maker isn't known. Phones and tablets do this by
              default.
            </span>
          )}
        </p>
      )}
    </div>
  );
}

/** Removes a device that won't come back (an old phone, a visitor). Asks once, inline. */
function Forget({ d, onDone }: { d: Device; onDone: () => void }) {
  const [asking, setAsking] = useState(false);
  const forget = useForget();
  if (!asking)
    return (
      <button
        class="self-start rounded-md px-2 py-1 text-xs font-medium text-gray-500 hover:bg-rose-50 hover:text-rose-700 dark:text-neutral-400 dark:hover:bg-rose-950/40 dark:hover:text-rose-300"
        onClick={() => setAsking(true)}
      >
        Forget this device…
      </button>
    );
  return (
    <div class="rounded-lg border border-rose-200 bg-rose-50/60 px-4 py-3 text-sm dark:border-rose-900/60 dark:bg-rose-950/20">
      <p class="font-medium">Forget {label(d)}?</p>
      <p class="mt-0.5 text-xs text-gray-600 dark:text-neutral-400">
        Its name and history are deleted. If it joins again, it shows up as a new device.
      </p>
      <div class="mt-3 flex gap-2">
        <button
          class="rounded-md bg-rose-600 px-2.5 py-1 text-xs font-medium text-white hover:bg-rose-700 disabled:opacity-60"
          disabled={forget.isPending}
          onClick={() => forget.mutate(d.mac, { onSuccess: onDone })}
        >
          Forget it
        </button>
        <button
          class="rounded-md px-2.5 py-1 text-xs font-medium text-gray-600 hover:bg-gray-100 dark:text-neutral-300 dark:hover:bg-neutral-800"
          onClick={() => setAsking(false)}
        >
          Keep it
        </button>
      </div>
    </div>
  );
}
