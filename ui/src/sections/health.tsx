// Internet and router: response time over the last 24 hours, outages this week, and the long-term history.
import { useLayoutEffect, useRef, useState } from 'preact/hooks';
import { DAY, HOUR, MIN, dur, fmtDay, fmtHour, fmtTime, type DayStat, type Health } from '../data/lib';
import { Icon } from '../components/icons';
import { useTip } from '../components/tip';

function useWidth<T extends HTMLElement>() {
  const ref = useRef<T>(null);
  const [w, setW] = useState(800);
  useLayoutEffect(() => {
    if (!ref.current) return;
    const ro = new ResizeObserver(([e]) => setW(Math.floor(e.contentRect.width)));
    ro.observe(ref.current);
    return () => ro.disconnect();
  }, []);
  return [ref, w] as const;
}

const niceCeil = (v: number) => {
  const m = [10, 20, 25, 50, 100, 200, 250, 500, 1000, 2000];
  return m.find((x) => x >= v) ?? Math.ceil(v / 1000) * 1000;
};

/** Response time of the internet and the router, last 24 hours, with outages shaded. */
export function ResponseChart({ h, now }: { h: Health; now: number }) {
  const [ref, W] = useWidth<HTMLDivElement>();
  const [hover, setHover] = useState<number | null>(null);
  const tip = useTip();
  const pts = h.points.filter((p) => p.t > now - DAY);
  if (!pts.length)
    return (
      <div ref={ref} class="py-12 text-center text-sm text-gray-500 dark:text-neutral-400">
        Checking every minute. The graph fills in over the next hour.
      </div>
    );
  const t0 = now - DAY,
    LW = 40,
    RW = W - LW - 56,
    H = 180,
    top = 8;
  const vals = pts
    .flatMap((p) => [p.internetMs, p.routerMs])
    .filter((v): v is number => v != null)
    .sort((a, b) => a - b);
  const ymax = niceCeil(Math.max(20, (vals[Math.floor(vals.length * 0.95)] ?? 20) * 1.3));
  const x = (t: number) => LW + ((t - t0) / DAY) * RW;
  const y = (v: number) => top + H - (Math.min(v, ymax) / ymax) * H;
  const line = (get: (p: (typeof pts)[0]) => number | null) => {
    let d = '',
      prev: number | null = null;
    for (const p of pts) {
      const v = get(p);
      if (v == null) {
        prev = null;
        continue;
      }
      d += `${prev === null || p.t - prev > 11 * MIN ? 'M' : 'L'}${x(p.t).toFixed(1)},${y(v).toFixed(1)}`;
      prev = p.t;
    }
    return d;
  };
  const outs = h.outages.filter((o) => o.end > t0);
  const ticks: number[] = [];
  const h0 = new Date(t0);
  h0.setMinutes(0, 0, 0);
  for (let t = h0.getTime() + HOUR; t <= now; t += HOUR) if (new Date(t).getHours() % 3 === 0) ticks.push(t);
  const last = [...pts].reverse();
  const lastI = last.find((p) => p.internetMs != null),
    lastR = last.find((p) => p.routerMs != null);
  const hp = hover === null ? null : pts.reduce((a, b) => (Math.abs(b.t - hover) < Math.abs(a.t - hover) ? b : a));
  return (
    <div ref={ref}>
      <svg
        width={W}
        height={H + top + 26}
        role="img"
        aria-label="Internet and router response time over the last 24 hours"
        onMouseLeave={() => {
          setHover(null);
          tip.hide();
        }}
      >
        {[0, 0.5, 1].map((f) => (
          <g>
            <line
              x1={LW}
              x2={LW + RW}
              y1={y(ymax * f)}
              y2={y(ymax * f)}
              class="stroke-gray-100 dark:stroke-neutral-800"
            />
            <text
              x={LW - 8}
              y={y(ymax * f) + 4}
              text-anchor="end"
              class="fill-gray-500 text-[11px] dark:fill-neutral-400"
            >
              {Math.round(ymax * f)}
              {f === 1 ? ' ms' : ''}
            </text>
          </g>
        ))}
        {outs.map((o) => (
          <rect
            x={x(Math.max(o.start, t0))}
            y={top}
            width={Math.max(2, x(Math.min(o.end, now)) - x(Math.max(o.start, t0)))}
            height={H}
            class="fill-rose-100 dark:fill-rose-900/45"
          />
        ))}
        {ticks.map((t) => (
          <text x={x(t)} y={H + top + 20} text-anchor="middle" class="fill-gray-500 text-[11px] dark:fill-neutral-400">
            {fmtHour(new Date(t).getHours())}
          </text>
        ))}
        <path
          d={line((p) => p.routerMs)}
          fill="none"
          stroke-width={2}
          stroke-linejoin="round"
          class="stroke-gray-400 dark:stroke-neutral-500"
        />
        <path
          d={line((p) => p.internetMs)}
          fill="none"
          stroke-width={2}
          stroke-linejoin="round"
          class="stroke-brand-600 dark:stroke-brand-400"
        />
        {lastI && (
          <text
            x={x(lastI.t) + 6}
            y={y(lastI.internetMs!) + 4}
            class="fill-gray-700 text-[11px] font-medium dark:fill-neutral-300"
          >
            Internet
          </text>
        )}
        {lastR && (
          <text
            x={x(lastR.t) + 6}
            y={Math.max(y(lastR.routerMs!) + 4, lastI ? y(lastI.internetMs!) + 16 : 0)}
            class="fill-gray-500 text-[11px] dark:fill-neutral-400"
          >
            Router
          </text>
        )}
        {hp && (
          <g>
            <line x1={x(hp.t)} x2={x(hp.t)} y1={top} y2={top + H} class="stroke-gray-300 dark:stroke-neutral-600" />
            {hp.routerMs != null && (
              <circle
                cx={x(hp.t)}
                cy={y(hp.routerMs)}
                r={4}
                stroke-width={2}
                class="fill-gray-400 stroke-white dark:fill-neutral-500 dark:stroke-neutral-900"
              />
            )}
            {hp.internetMs != null && (
              <circle
                cx={x(hp.t)}
                cy={y(hp.internetMs)}
                r={4}
                stroke-width={2}
                class="fill-brand-600 stroke-white dark:fill-brand-400 dark:stroke-neutral-900"
              />
            )}
          </g>
        )}
        <rect
          x={LW}
          y={top}
          width={RW}
          height={H}
          class="fill-transparent"
          onMouseMove={(e) => {
            const r = (e.currentTarget as SVGRectElement).getBoundingClientRect();
            const t = t0 + ((e.clientX - r.left) / RW) * DAY;
            setHover(t);
            const p = pts.reduce((a, b) => (Math.abs(b.t - t) < Math.abs(a.t - t) ? b : a));
            const o = outs.find((o) => t >= o.start && t <= o.end);
            tip.show(
              e,
              <>
                <b class="font-semibold">{fmtTime(p.t)}</b>
                <br />
                {o ? (
                  <>
                    {o.what === 'router' ? "Router didn't answer" : 'Internet down'} {fmtTime(o.start)}–
                    {o.ongoing ? 'now' : fmtTime(o.end)}
                    <br />
                  </>
                ) : null}
                Internet {p.internetMs != null ? `${Math.round(p.internetMs)} ms` : 'no answer'} · Router{' '}
                {p.routerMs != null ? `${Math.round(p.routerMs)} ms` : 'no answer'}
              </>,
            );
          }}
        />
      </svg>
      <div class="mt-2 flex flex-wrap items-center gap-x-5 gap-y-1 text-xs text-gray-500 dark:text-neutral-400">
        <span class="flex items-center gap-1.5">
          <i class="inline-block h-0.5 w-4 rounded bg-brand-600 dark:bg-brand-400" />
          Internet (time to reach Cloudflare)
        </span>
        <span class="flex items-center gap-1.5">
          <i class="inline-block h-0.5 w-4 rounded bg-gray-400 dark:bg-neutral-500" />
          Router
        </span>
        <span class="flex items-center gap-1.5">
          <i class="inline-block h-2.5 w-3 rounded-sm bg-rose-100 dark:bg-rose-900/60" />
          Outage
        </span>
        <span class="ml-auto">Lower is faster</span>
      </div>
    </div>
  );
}

/** Outages in the last 7 days, newest first. */
export function OutageList({ h }: { h: Health }) {
  if (h.lastCheck == null)
    return <p class="px-5 py-10 text-center text-sm text-gray-500 dark:text-neutral-400">No checks yet.</p>;
  if (!h.outages.length)
    return (
      <div class="flex flex-col items-center gap-2 px-5 py-10 text-center text-sm">
        <span class="grid size-9 place-items-center rounded-full bg-emerald-50 text-emerald-700 dark:bg-emerald-950 dark:text-emerald-400">
          <Icon name="ok" class="size-4" />
        </span>
        <span class="font-medium">No outages this week</span>
        <span class="text-xs text-gray-500 dark:text-neutral-400">
          The internet answered every check while this PC was on.
        </span>
      </div>
    );
  return (
    <ul class="max-h-72 divide-y divide-gray-100 overflow-auto dark:divide-neutral-800">
      {h.outages.map((o) => (
        <li class="flex items-start gap-3 px-5 py-3 text-sm">
          <Icon
            name="warn"
            class={`mt-0.5 size-4 shrink-0 ${o.what === 'router' ? 'text-rose-600 dark:text-rose-400' : 'text-amber-600 dark:text-amber-400'}`}
          />
          <span class="min-w-0 flex-1">
            <span class="font-medium">{o.what === 'router' ? "Router didn't answer" : 'Internet down'}</span>
            {o.ongoing && (
              <span class="ml-1.5 rounded bg-rose-50 px-1.5 py-px text-[10px] font-semibold text-rose-700 dark:bg-rose-950 dark:text-rose-300">
                Now
              </span>
            )}
            <span class="block text-xs text-gray-500 dark:text-neutral-400">
              {fmtDay(o.start)}, {fmtTime(o.start)} – {o.ongoing ? 'now' : fmtTime(o.end)}
            </span>
          </span>
          <span class="num shrink-0 text-xs text-gray-500 dark:text-neutral-400">{dur(o.end - o.start)}</span>
        </li>
      ))}
    </ul>
  );
}

/** Long-term history, one column per day: devices, new devices, internet downtime (small multiples, same days). */
export function History({ daily }: { daily: DayStat[] }) {
  const [ref, W] = useWidth<HTMLDivElement>();
  const tip = useTip();
  if (daily.length < 2)
    return (
      <div ref={ref} class="py-10 text-center text-sm text-gray-500 dark:text-neutral-400">
        Fills in day by day. Each day is kept for good, so trends show up over the months.
      </div>
    );
  // every day from the first to today, gaps included
  const first = new Date(daily[0].day + 'T00:00'),
    byDay = new Map(daily.map((d) => [d.day, d]));
  const days: { key: string; t: number; s?: DayStat }[] = [];
  for (const d = new Date(first); d <= new Date(); d.setDate(d.getDate() + 1)) {
    const key = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
    days.push({ key, t: d.getTime(), s: byDay.get(key) });
  }
  const LW = 132,
    RW = W - LW,
    cw = RW / days.length,
    gap = cw > 6 ? 2 : 1;
  const rows: { name: string; get: (s: DayStat) => number; cls: string; unit: string; h: number }[] = [
    { name: 'Different devices', get: (s) => s.devices, cls: 'fill-brand-500 dark:fill-brand-400', unit: '', h: 64 },
    { name: 'New devices', get: (s) => s.newDevices, cls: 'fill-brand-300 dark:fill-brand-700', unit: '', h: 28 },
    {
      name: 'Internet down',
      get: (s) => s.internetDownMin,
      cls: 'fill-rose-400 dark:fill-rose-500',
      unit: ' min',
      h: 28,
    },
  ];
  let yo = 0;
  const layout = rows.map((r) => {
    const o = { ...r, y: yo, max: Math.max(1, ...days.map((d) => (d.s ? r.get(d.s) : 0))) };
    yo += r.h + 14;
    return o;
  });
  const H = yo + 8;
  const labelEvery = Math.ceil(days.length / Math.max(2, Math.floor(RW / 70)));
  return (
    <div ref={ref}>
      <svg width={W} height={H + 16} role="img" aria-label="Devices, new devices and internet downtime per day">
        {layout.map((r) => (
          <g>
            <text x={0} y={r.y + 12} class="fill-gray-700 text-xs dark:fill-neutral-300">
              {r.name}
            </text>
            <text x={0} y={r.y + 26} class="fill-gray-500 text-[11px] dark:fill-neutral-400">
              up to {r.max}
              {r.unit}
            </text>
            <line x1={LW} x2={W} y1={r.y + r.h} y2={r.y + r.h} class="stroke-gray-200 dark:stroke-neutral-800" />
            {days.map((d, i) => {
              const v = d.s ? r.get(d.s) : 0;
              if (!v) return null;
              const bh = Math.max(2, (v / r.max) * r.h);
              const bw = Math.max(1, Math.min(cw - gap, 12));
              return (
                <rect
                  x={LW + i * cw + (cw - bw) / 2}
                  y={r.y + r.h - bh}
                  width={bw}
                  height={bh}
                  rx={Math.min(2, bw / 3)}
                  class={r.cls}
                />
              );
            })}
          </g>
        ))}
        {days.map((d, i) => (
          <>
            {i % labelEvery === 0 && (
              <text x={LW + i * cw} y={H + 10} class="fill-gray-500 text-[11px] dark:fill-neutral-400">
                {new Date(d.t).toLocaleDateString([], { month: 'short', day: 'numeric' })}
              </text>
            )}
            <rect
              x={LW + i * cw}
              y={0}
              width={cw}
              height={H}
              class="fill-transparent hover:fill-gray-900/[0.03] dark:hover:fill-white/[0.04]"
              onMouseMove={(e) =>
                tip.show(
                  e,
                  d.s ? (
                    <>
                      <b class="font-semibold">
                        {new Date(d.t).toLocaleDateString([], { weekday: 'short', month: 'short', day: 'numeric' })}
                      </b>
                      <br />
                      {d.s.devices} devices (up to {d.s.peak} at once)
                      <br />
                      {d.s.newDevices
                        ? `${d.s.newDevices} new device${d.s.newDevices > 1 ? 's' : ''}`
                        : 'No new devices'}
                      <br />
                      {d.s.internetMs != null
                        ? `Internet down ${d.s.internetDownMin} min · typical ${Math.round(d.s.internetMs)} ms`
                        : 'No internet checks'}
                    </>
                  ) : (
                    <>
                      {new Date(d.t).toLocaleDateString([], { weekday: 'short', month: 'short', day: 'numeric' })}
                      <br />
                      No data (PC was off)
                    </>
                  ),
                )
              }
              onMouseLeave={tip.hide}
            />
          </>
        ))}
      </svg>
    </div>
  );
}
