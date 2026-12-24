// The device charts: the week timeline (one bar per device, striped where the PC was off) and the busy-hours heatmap.
import { useLayoutEffect, useRef, useState } from 'preact/hooks';
import { DAY, HOUR, MIN, dur, offGaps, fmtDay, fmtHour, fmtTime, label, type Device, type Presence } from '../data/lib';
import { dayIndex, hourStart, lastWeek } from '../data/days';
import { useTip } from './tip';

function useWidth<T extends HTMLElement>() {
  const ref = useRef<T>(null);
  const [w, setW] = useState(900);
  useLayoutEffect(() => {
    if (!ref.current) return;
    const ro = new ResizeObserver(([e]) => setW(Math.floor(e.contentRect.width)));
    ro.observe(ref.current);
    return () => ro.disconnect();
  }, []);
  return [ref, w] as const;
}

/** When each device was on the Wi-Fi during the last 24 hours. One row per device, night hours shaded. */
export function Timeline({ devices, p, now }: { devices: Device[]; p: Presence; now: number }) {
  const [ref, W] = useWidth<HTMLDivElement>();
  const tip = useTip();
  const t0 = now - DAY;
  const LW = Math.min(180, Math.max(110, W * 0.2)),
    RW = W - LW - 4,
    RH = 26;
  const x = (t: number) => LW + ((Math.max(t, t0) - t0) / DAY) * RW;
  const rows = devices
    .filter((d) => p.present.get(d.mac)?.some((on, i) => on && p.scans[i].t > t0))
    .sort((a, b) => Number(p.onlineNow(b.mac)) - Number(p.onlineNow(a.mac)) || label(a).localeCompare(label(b)));
  if (!rows.length)
    return (
      <div ref={ref} class="py-10 text-center text-sm text-gray-500 dark:text-neutral-400">
        No scans in the last 24 hours yet.
      </div>
    );
  const H = rows.length * RH + 26;

  const nights: [number, number][] = [];
  for (let d = new Date(t0); d.getTime() < now + DAY; d.setDate(d.getDate() + 1)) {
    const m = new Date(d);
    m.setHours(0, 0, 0, 0);
    const a = Math.max(m.getTime(), t0),
      z = Math.min(m.setHours(6), now);
    if (z > a) nights.push([a, z]);
  }
  const ticks: number[] = [];
  const h0 = new Date(t0);
  h0.setMinutes(0, 0, 0);
  for (let t = h0.getTime() + HOUR; t <= now; t += HOUR) if (new Date(t).getHours() % 3 === 0) ticks.push(t);

  return (
    <div ref={ref}>
      <svg width={W} height={H} role="img" aria-label="When each device was on the Wi-Fi in the last 24 hours">
        <defs>
          <pattern id="tl-off" width="5" height="5" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
            <rect width="1.5" height="5" class="fill-gray-300 dark:fill-neutral-700" />
          </pattern>
        </defs>
        {nights.map(([a, z]) => (
          <rect x={x(a)} y={0} width={x(z) - x(a)} height={H - 26} class="fill-gray-100 dark:fill-neutral-800/60" />
        ))}
        {offGaps(p, t0, now).map(([a, z]) => (
          <rect
            x={x(a)}
            y={0}
            width={Math.max(x(z) - x(a), 2)}
            height={H - 26}
            fill="url(#tl-off)"
            onMouseMove={(e) =>
              tip.show(
                e,
                <>
                  <b class="font-semibold">No scans</b> {fmtTime(a)} – {fmtTime(z)}
                  <br />
                  This PC was off or asleep, so nothing was recorded
                </>,
              )
            }
            onMouseLeave={tip.hide}
          />
        ))}
        {ticks.map((t) => (
          <g>
            <line x1={x(t)} x2={x(t)} y1={0} y2={H - 22} class="stroke-gray-200 dark:stroke-neutral-800" />
            <text x={x(t)} y={H - 6} text-anchor="middle" class="fill-gray-500 text-[11px] dark:fill-neutral-400">
              {fmtHour(new Date(t).getHours())}
            </text>
          </g>
        ))}
        {rows.map((d, r) => {
          const y = r * RH,
            on = p.present.get(d.mac)!,
            segs: [number, number][] = [];
          let start: number | null = null;
          for (let i = 0; i <= p.scans.length; i++) {
            const cont = i < p.scans.length && on[i] && (start === null || p.scans[i].t - p.scans[i - 1].t < p.gap);
            if (cont && start === null) start = i;
            if ((!cont || i === p.scans.length) && start !== null) {
              const end = cont ? i : i - 1;
              segs.push([p.scans[start].t, Math.min(p.scans[end].t + p.every, now)]);
              start = i < p.scans.length && on[i] ? i : null;
            }
          }
          // same name twice (two "iPhone"s): add the end of the address, as the device list does
          const name =
            devices.filter((x) => label(x) === label(d)).length > 1
              ? `${label(d)} .${d.ip.split('.').pop()}`
              : label(d);
          return (
            <g>
              <text x={0} y={y + RH / 2 + 4} class="fill-gray-700 text-xs dark:fill-neutral-300">
                {name.length > 22 ? name.slice(0, 21) + '…' : name}
              </text>
              <line
                x1={LW}
                x2={LW + RW}
                y1={y + RH / 2}
                y2={y + RH / 2}
                class="stroke-gray-100 dark:stroke-neutral-800/70"
              />
              {segs
                .filter(([, en]) => en > t0)
                .map(([st, en]) => {
                  const x1 = x(st),
                    x2 = Math.max(x(en), x1 + 3),
                    live = en >= now - MIN && p.onlineNow(d.mac);
                  return (
                    <rect
                      x={x1}
                      y={y + 8}
                      width={x2 - x1}
                      height={RH - 16}
                      rx={3}
                      class="fill-brand-500 transition-opacity hover:opacity-80 dark:fill-brand-400"
                      onMouseMove={(e) =>
                        tip.show(
                          e,
                          <>
                            <b class="font-semibold">{name}</b>
                            <br />
                            {fmtTime(st)} – {live ? 'now' : fmtTime(en)} · {dur(en - st)}
                          </>,
                        )
                      }
                      onMouseLeave={tip.hide}
                    />
                  );
                })}
            </g>
          );
        })}
      </svg>
    </div>
  );
}

const RAMP = ['fill-seq-1', 'fill-seq-2', 'fill-seq-3', 'fill-seq-4', 'fill-seq-5', 'fill-seq-6', 'fill-seq-7'];

/** How many devices are usually on the Wi-Fi: days down the side, hours across. Darker = busier. */
export function Heatmap({ p, now }: { p: Presence; now: number }) {
  const [ref, W] = useWidth<HTMLDivElement>();
  const tip = useTip();
  const week = lastWeek(now);
  const cells: (number | null)[][] = Array.from({ length: 7 }, () => Array(24).fill(null));
  p.scans.forEach((s, i) => {
    const d = dayIndex(s.t, week),
      h = new Date(s.t).getHours();
    if (d >= 0) cells[d][h] = Math.max(cells[d][h] ?? 0, p.counts[i]);
  });
  const max = Math.max(1, ...cells.flat().map((v) => v ?? 0));
  const LW = 44,
    gap = 2,
    cw = (W - LW) / 24,
    ch = 22;
  const H = 7 * (ch + gap) + 22;
  const step = (v: number) => Math.min(RAMP.length - 1, Math.floor((v / max) * (RAMP.length - 0.001)));
  const hasData = cells.flat().some((v) => v !== null);
  return (
    <div ref={ref}>
      <svg width={W} height={H} role="img" aria-label="Devices online for each hour of the last 7 days">
        {cells.map((row, d) => {
          const day = week[d].start;
          return (
            <g>
              <text x={0} y={d * (ch + gap) + ch / 2 + 4} class="fill-gray-500 text-[11px] dark:fill-neutral-400">
                {new Date(day).toLocaleDateString([], { weekday: 'short' })}
              </text>
              {row.map((v, h) => {
                const cx = LW + h * cw,
                  cy = d * (ch + gap),
                  begins = hourStart(week[d], h),
                  // not here yet, or skipped when the clocks went forward
                  blank = begins === null || begins > now;
                return v === null ? (
                  <rect
                    x={cx + gap / 2}
                    y={cy}
                    width={cw - gap}
                    height={ch}
                    rx={3}
                    class={blank ? 'fill-transparent' : 'fill-gray-100 dark:fill-neutral-800/60'}
                    onMouseMove={(e) =>
                      !blank &&
                      tip.show(
                        e,
                        <>
                          {fmtDay(day)}, {fmtHour(h)}
                          <br />
                          No scan (PC was off)
                        </>,
                      )
                    }
                    onMouseLeave={tip.hide}
                  />
                ) : (
                  <rect
                    x={cx + gap / 2}
                    y={cy}
                    width={cw - gap}
                    height={ch}
                    rx={3}
                    class={`${RAMP[step(v)]} transition-opacity hover:opacity-80`}
                    onMouseMove={(e) =>
                      tip.show(
                        e,
                        <>
                          <b class="font-semibold">
                            {v} device{v === 1 ? '' : 's'}
                          </b>
                          <br />
                          {fmtDay(day)}, {fmtHour(h)}–{fmtHour((h + 1) % 24)}
                        </>,
                      )
                    }
                    onMouseLeave={tip.hide}
                  />
                );
              })}
            </g>
          );
        })}
        {[0, 3, 6, 9, 12, 15, 18, 21].map((h) => (
          <text x={LW + h * cw + 1} y={H - 6} class="fill-gray-500 text-[11px] dark:fill-neutral-400">
            {fmtHour(h)}
          </text>
        ))}
      </svg>
      <div class="mt-3 flex items-center justify-between text-xs text-gray-500 dark:text-neutral-400">
        <span>{hasData ? `Busiest hour had ${max} devices` : 'Fills in as scans pile up over the week.'}</span>
        <span class="flex items-center gap-1.5">
          Fewer
          {RAMP.map((c) => (
            <svg width="14" height="10">
              <rect width="14" height="10" rx="2" class={c} />
            </svg>
          ))}
          More
          <svg width="14" height="10" class="ml-3">
            <rect width="14" height="10" rx="2" class="fill-gray-100 dark:fill-neutral-800" />
          </svg>
          No scan
        </span>
      </div>
    </div>
  );
}
