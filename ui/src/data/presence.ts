// Presence: when each device was on, worked out from the scans. The comings and goings, the timelines and a device's week
// are all drawn from this. No imports that need a browser, so ui/tests/ can run it.
import { MIN, dayIndex, fmtHour, lastWeek, midnight, usualHours } from './days.ts';
import type { Dashboard } from './lib';

/** Longer than this between scans means the PC was off or asleep: no joins or leaves are invented across it.
 *  Follows the scan interval, the longest one in use that week (same rule as gap_ms in src-tauri/src/store/mod.rs). */
const gapFor = (scanMinutes: number) => Math.max(40, Math.floor((scanMinutes * 3) / 2) + 10) * MIN;

/** A device started ("join") or stopped ("leave") answering scans. `was`: how long it had been away (join)
 *  or connected (leave), when the change before it is in the scan history and the PC was on ever since. */
export interface FeedEvent {
  t: number;
  mac: string;
  type: 'new' | 'join' | 'leave';
  was?: number;
}

export interface Presence {
  scans: { t: number; macs: Set<string> }[];
  /** mac -> present at scan i (one missed scan is ignored, so napping phones don't flicker) */
  present: Map<string, boolean[]>;
  onlineNow: (mac: string) => boolean;
  /** Since when a device has been on without a break. `joined` is false when nobody saw it arrive: it was already on
   *  at the first scan, or at the first one after the PC was off. */
  onlineSince: (mac: string) => { t: number; joined: boolean } | null;
  events: FeedEvent[];
  counts: number[];
  /** Time between scans (Settings), and the longest gap still counted as continuous. */
  every: number;
  gap: number;
}

/** Stretches between from and to with no scans (the PC was off or asleep), so charts can show them as "no data"
 *  instead of letting every device look offline. */
export function offGaps(p: Presence, from: number, to: number): [number, number][] {
  const out: [number, number][] = [];
  for (let i = 1; i < p.scans.length; i++) {
    const a = p.scans[i - 1].t,
      b = p.scans[i].t;
    if (b - a >= p.gap && b > from && a < to) out.push([Math.max(a + p.every, from), Math.min(b, to)]);
  }
  const last = p.scans.at(-1)?.t;
  if (last != null && to - last >= p.gap) out.push([Math.max(last + p.every, from), to]);
  return out.filter(([a, z]) => z > a);
}

export function presence(data: Pick<Dashboard, 'scans' | 'devices' | 'settings' | 'slowestScanMinutes'>): Presence {
  const every = (data.settings?.scanMinutes || 15) * MIN,
    GAP = gapFor(data.slowestScanMinutes);
  const scans = data.scans.map((s) => ({ t: s.t ?? 0, macs: new Set(s.macs) })).sort((a, b) => a.t - b.t);
  const n = scans.length;
  const present = new Map<string, boolean[]>();
  for (const d of data.devices) {
    present.set(
      d.mac,
      scans.map((s, i) => {
        if (s.macs.has(d.mac)) return true;
        const prev = scans[i - 1],
          next = scans[i + 1];
        // missed once but seen just before and after (or this is the latest scan): still here
        return !!(prev && prev.macs.has(d.mac) && s.t - prev.t < GAP && (!next || next.macs.has(d.mac)));
      }),
    );
  }
  const onlineNow = (mac: string) => n > 0 && !!present.get(mac)?.[n - 1];
  const onlineSince = (mac: string) => {
    const p = present.get(mac);
    if (!p || !p[n - 1]) return null;
    let i = n - 1;
    const watched = () => i > 0 && scans[i].t - scans[i - 1].t < GAP;
    while (watched() && p[i - 1]) i--;
    return { t: scans[i].t, joined: watched() };
  };
  const firstSeen = new Map(data.devices.map((d) => [d.mac, d.firstSeen ?? 0]));
  const events: FeedEvent[] = [];
  const lastChange = new Map<string, number>();
  for (let i = 1; i < n; i++) {
    if (scans[i].t - scans[i - 1].t >= GAP) {
      lastChange.clear(); // what happened while the PC was off is not known
      continue;
    }
    for (const [mac, p] of present) {
      const t = scans[i].t,
        prev = lastChange.get(mac);
      const was = prev != null ? t - prev : undefined;
      if (!p[i - 1] && p[i]) {
        events.push({ t, mac, type: firstSeen.get(mac) === t ? 'new' : 'join', was });
        lastChange.set(mac, t);
      }
      if (p[i - 1] && !p[i]) {
        events.push({ t, mac, type: 'leave', was });
        lastChange.set(mac, t);
      }
    }
  }
  events.sort((a, b) => b.t - a.t);
  const counts = scans.map((_, i) => {
    let c = 0;
    for (const p of present.values()) if (p[i]) c++;
    return c;
  });
  return { scans, present, onlineNow, onlineSince, events, counts, every, gap: GAP };
}

// ---------- one device ----------
export interface DeviceStats {
  /** Distinct days it was on the Wi-Fi in the last 7. */
  days: number;
  /** Time on the Wi-Fi in the last 7 days. */
  online: number;
  /** For each hour of the day: share (0-1) of days it was on at that hour, of the days the PC scanned then. */
  hours: number[];
  /** The usual stretch, for example "6 PM – 11 PM", or null. */
  usual: string | null;
}

function usualText(hours: number[]) {
  const run = usualHours(hours);
  if (!run) return null;
  const [from, to] = run;
  // one hour short of the whole day is still "all day"
  if (to - from === 24 || (to + 1) % 24 === from) return 'All day';
  return `${fmtHour(from)} – ${fmtHour(to)}`;
}

export function deviceStats(mac: string, p: Presence): DeviceStats {
  const on = p.present.get(mac) ?? [];
  const daysOn = new Set<string>(),
    seen: Set<string>[] = Array.from({ length: 24 }, () => new Set()),
    scanned: Set<string>[] = Array.from({ length: 24 }, () => new Set());
  let online = 0;
  const weekStart = midnight(Date.now(), -6);
  p.scans.forEach((s, i) => {
    if (s.t < weekStart) return; // this week = today and the 6 days before
    const d = new Date(s.t),
      key = d.toDateString(),
      h = d.getHours();
    scanned[h].add(key);
    if (!on[i]) return;
    daysOn.add(key);
    seen[h].add(key);
    const next = p.scans[i + 1];
    online += next && next.t - s.t < p.gap ? next.t - s.t : p.every;
  });
  const hours = seen.map((s, h) => (scanned[h].size ? s.size / scanned[h].size : 0));
  return { days: daysOn.size, online, hours, usual: usualText(hours) };
}

/** For each of the last 7 days (oldest first): the share of that day's scans the device answered, or null when
 *  the PC made no scans that day. Drawn as the small bars in the device list. */
export function weekStrip(mac: string, p: Presence): (number | null)[] {
  const on = p.present.get(mac) ?? [];
  const week = lastWeek(Date.now());
  const scans = Array(7).fill(0),
    seen = Array(7).fill(0);
  p.scans.forEach((s, i) => {
    const day = dayIndex(s.t, week);
    if (day < 0) return;
    scans[day]++;
    if (on[i]) seen[day]++;
  });
  return scans.map((n, i) => (n ? seen[i] / n : null));
}
